//! Tema Kilat (TOML) → tema gpui-component (warna UI + highlight syntax).

use std::{fs, sync::Arc};

use gpui_kit::component::{Theme, highlighter::HighlightTheme};
use gpui_kit::*;
use kilat_config::{ConfigDir, Settings};
use kilat_syntax::Scope;
use kilat_theme::{DEFAULT_THEME, Rgba as ThemeRgba, Theme as KilatThemeData, ThemeError};

/// Tema aktif, dibaca editor untuk warna kurung.
pub struct KilatTheme(pub Arc<KilatThemeData>);

impl Global for KilatTheme {}

pub fn hsla(color: ThemeRgba) -> Hsla {
    rgba(color.to_u32()).into()
}

/// Tema sesuai `settings.toml`: bawaan dulu, lalu `<config>/themes/<nama>.toml`,
/// lalu tema VS Code `<config>/themes/<nama>.json`.
/// Tema yang tidak ditemukan/rusak dilaporkan di log dan diganti Kilat Dark.
pub fn load(settings: &Settings, dir: Option<&ConfigDir>) -> KilatThemeData {
    let name = settings.theme.name.as_str();
    let theme = KilatThemeData::builtin(name)
        .or_else(|err| match (err, dir) {
            (ThemeError::Unknown(_), Some(dir)) => load_user_theme(dir, name),
            (err, _) => Err(err),
        })
        .unwrap_or_else(|err| {
            tracing::error!("tema `{name}` tidak bisa dipakai: {err}; memakai {DEFAULT_THEME}");
            fallback_theme()
        });
    match theme
        .clone()
        .with_bracket_colors(&settings.theme.bracket_colors)
    {
        Ok(theme) => theme,
        Err(err) => {
            tracing::warn!("theme.bracket_colors: {err}");
            theme
        }
    }
}

fn fallback_theme() -> KilatThemeData {
    // Tema bawaan divalidasi oleh test kilat-theme; kegagalan di sini berarti
    // binary rusak, jadi jatuh ke tema minimal yang selalu valid.
    KilatThemeData::builtin(DEFAULT_THEME).unwrap_or_else(|_| KilatThemeData {
        name: DEFAULT_THEME.to_string(),
        appearance: kilat_theme::Appearance::Dark,
        colors: kilat_theme::UiColors {
            background: rgb(0x282C34),
            foreground: rgb(0xABB2BF),
            selection: rgb(0x3E4451),
            cursor: rgb(0x528BFF),
            line_highlight: rgb(0x2C313C),
            gutter: rgb(0x8C94A3),
            gutter_active: rgb(0xE6EAF2),
            sidebar: rgb(0x1B1E24),
            border: rgb(0x181A1F),
            muted: rgb(0x9AA1AE),
            accent: rgb(0xD6E4FF),
            strong: rgb(0xE6EAF2),
            row_active: rgb(0x23272F),
            row_hover: rgb(0x262A32),
            raised: rgb(0x3A404D),
            field_border: rgb(0x747C91),
            match_background: rgb(0x434A59),
            match_text: rgb(0xF0F2F5),
            guide: rgb(0x343A45),
            error: rgb(0xE06C75),
            warning: rgb(0xE5C07B),
        },
        syntax: Default::default(),
        brackets: Vec::new(),
        unmatched_bracket: rgb(0xFF5555),
    })
}

fn rgb(value: u32) -> ThemeRgba {
    let [_, r, g, b] = value.to_be_bytes();
    ThemeRgba { r, g, b, a: 255 }
}

/// Nama tema user hanya boleh huruf/angka/`-`/`_` (dipakai sebagai nama file).
fn load_user_theme(dir: &ConfigDir, name: &str) -> Result<KilatThemeData, ThemeError> {
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(ThemeError::Unknown(name.to_string()));
    }
    let themes = dir.root().join("themes");
    if let Ok(source) = fs::read_to_string(themes.join(format!("{name}.toml"))) {
        return KilatThemeData::parse(&source);
    }
    // Tema VS Code (JSON/JSONC) diimpor apa adanya (T16).
    let source = fs::read_to_string(themes.join(format!("{name}.json")))
        .map_err(|_| ThemeError::Unknown(name.to_string()))?;
    kilat_theme::import_vscode(&source, name)
}

/// Pasang tema ke gpui-component dan simpan sebagai global [`KilatTheme`].
pub fn apply(theme: &KilatThemeData, cx: &mut App) {
    let highlight = highlight_theme(theme);
    let c = &theme.colors;
    Theme::update(cx, |ui| {
        ui.background = hsla(c.background);
        ui.foreground = hsla(c.foreground);
        ui.border = hsla(c.border);
        ui.selection = hsla(c.selection);
        ui.caret = hsla(c.cursor);
        ui.accent = hsla(c.line_highlight);
        ui.accent_foreground = hsla(c.foreground);
        ui.muted_foreground = hsla(c.muted);
        ui.sidebar = hsla(c.sidebar);
        ui.sidebar_foreground = hsla(c.foreground);
        ui.sidebar_border = hsla(c.border);
        ui.tab_bar = hsla(c.sidebar);
        ui.tab = hsla(c.sidebar);
        ui.tab_active = hsla(c.background);
        ui.tab_foreground = hsla(c.muted);
        ui.tab_active_foreground = hsla(c.foreground);
        ui.list_hover = hsla(c.line_highlight);
        ui.list_active = hsla(c.selection);
        ui.status_bar = hsla(c.sidebar);
        ui.status_bar_border = hsla(c.border);
        ui.title_bar = hsla(c.sidebar);
        ui.title_bar_border = hsla(c.border);
        ui.danger = hsla(c.error);
        ui.warning = hsla(c.warning);
        ui.ring = hsla(c.accent);
        if let Some(highlight) = highlight.clone() {
            ui.highlight_theme = Arc::new(highlight);
        }
    });
    tracing::info!(theme = theme.name, "tema diterapkan");
    cx.set_global(KilatTheme(Arc::new(theme.clone())));
}

/// Tema aktif, atau tema bawaan selama [`apply`] belum dipanggil (di test).
pub fn active(cx: &App) -> Arc<KilatThemeData> {
    match cx.try_global::<KilatTheme>() {
        Some(theme) => theme.0.clone(),
        None => Arc::new(fallback_theme()),
    }
}

/// Nama style highlight gpui-component → scope Kilat.
const HIGHLIGHT_SCOPES: &[(&str, Scope)] = &[
    ("keyword", Scope::Keyword),
    ("preproc", Scope::Keyword),
    ("emphasis", Scope::Keyword),
    ("function", Scope::Function),
    ("link_uri", Scope::Function),
    ("link_text", Scope::Function),
    ("type", Scope::Type),
    ("constructor", Scope::Type),
    ("enum", Scope::Type),
    ("variant", Scope::Type),
    ("variable", Scope::Variable),
    ("variable.special", Scope::Keyword),
    ("property", Scope::Property),
    ("string", Scope::String),
    ("string.escape", Scope::String),
    ("string.regex", Scope::String),
    ("string.special", Scope::String),
    ("string.special.symbol", Scope::String),
    ("text.literal", Scope::String),
    ("text.code.span", Scope::String),
    ("number", Scope::Constant),
    ("boolean", Scope::Constant),
    ("constant", Scope::Constant),
    ("attribute", Scope::Constant),
    ("emphasis.strong", Scope::Constant),
    ("comment", Scope::Comment),
    ("comment.doc", Scope::Comment),
    ("tag", Scope::Tag),
    ("tag.doctype", Scope::Tag),
    ("title", Scope::Tag),
    ("punctuation", Scope::Punctuation),
    ("punctuation.bracket", Scope::Punctuation),
    ("punctuation.delimiter", Scope::Punctuation),
    ("punctuation.special", Scope::Punctuation),
    ("punctuation.list_marker", Scope::Punctuation),
    ("operator", Scope::Operator),
];

/// Bangun `HighlightTheme` lewat format JSON publiknya (field gaya bersifat
/// privat di gpui-component).
fn highlight_theme(theme: &KilatThemeData) -> Option<HighlightTheme> {
    let c = &theme.colors;
    let mut syntax = serde_json::Map::new();
    for (name, scope) in HIGHLIGHT_SCOPES {
        let mut style = serde_json::Map::new();
        style.insert("color".into(), theme.color(*scope).to_string().into());
        match *name {
            "emphasis" | "comment.doc" => {
                style.insert("font_style".into(), "italic".into());
            }
            "emphasis.strong" | "title" => {
                style.insert("font_weight".into(), 700.into());
            }
            _ => {}
        }
        syntax.insert((*name).into(), style.into());
    }
    let value = serde_json::json!({
        "name": theme.name,
        "appearance": match theme.appearance {
            kilat_theme::Appearance::Dark => "dark",
            kilat_theme::Appearance::Light => "light",
        },
        "style": {
            "editor.background": c.background.to_string(),
            "editor.foreground": c.foreground.to_string(),
            "editor.active_line.background": c.line_highlight.to_string(),
            "editor.line_number": c.gutter.to_string(),
            "editor.active_line_number": c.gutter_active.to_string(),
            "editor.gutter.background": c.background.to_string(),
            "error": c.error.to_string(),
            "warning": c.warning.to_string(),
            "syntax": syntax,
        }
    });
    serde_json::from_value(value)
        .inspect_err(|err| tracing::error!("gagal membangun highlight theme: {err}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, component::Theme};
    use kilat_config::Settings;

    use super::{apply, highlight_theme, hsla, load};

    #[test]
    fn kilat_dark_converts_to_highlight_theme() {
        let theme = load(&Settings::default(), None);
        assert_eq!(theme.name, "kilat-dark");
        let highlight = highlight_theme(&theme).expect("highlight theme valid");
        let keyword = highlight.style.syntax.style("keyword").unwrap();
        assert_eq!(
            keyword.color,
            Some(super::hsla(theme.color(kilat_syntax::Scope::Keyword)))
        );
        // Capture bertitik jatuh ke prefiks: keyword.function → keyword.
        assert!(highlight.style.syntax.style("keyword.function").is_some());
        assert!(highlight.style.editor_background.is_some());
    }

    /// AC T21: warna kolom kiri, tulisan redup, dan nomor baris diteruskan ke
    /// komponen. Yang benar-benar tergambar diperiksa oleh `ui_shots`.
    #[gpui_kit::test]
    fn apply_colors_the_sidebar_muted_text_and_line_numbers(cx: &mut TestAppContext) {
        let theme = load(&Settings::default(), None);
        let c = &theme.colors;
        cx.update(|cx| {
            gpui_kit::init(cx);
            apply(&theme, cx);
            let ui = Theme::global(cx);
            assert_eq!(ui.sidebar, hsla(c.sidebar));
            assert_eq!(ui.muted_foreground, hsla(c.muted));
            let editor = &ui.highlight_theme.style;
            assert_eq!(editor.editor_line_number, Some(hsla(c.gutter)));
            assert_eq!(
                editor.editor_active_line_number,
                Some(hsla(c.gutter_active))
            );
        });
    }

    #[test]
    fn unknown_theme_falls_back_and_user_themes_load() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = kilat_config::ConfigDir::new(tmp.path());
        std::fs::create_dir_all(tmp.path().join("themes")).unwrap();
        std::fs::write(
            tmp.path().join("themes/terang.toml"),
            "name = \"terang\"\nappearance = \"light\"\n[colors]\nbackground = \"#FFFFFF\"\nforeground = \"#000000\"\nselection = \"#DDDDDD\"\ncursor = \"#0000FF\"\n",
        )
        .unwrap();

        let mut settings = Settings::default();
        settings.theme.name = "terang".into();
        assert_eq!(load(&settings, Some(&dir)).name, "terang");

        settings.theme.name = "../../etc/passwd".into();
        assert_eq!(load(&settings, Some(&dir)).name, "kilat-dark");
        settings.theme.name = "tidak-ada".into();
        assert_eq!(load(&settings, Some(&dir)).name, "kilat-dark");
    }

    /// T16: tema VS Code di folder themes dipakai lewat `theme.name`.
    #[test]
    fn vscode_theme_json_is_imported() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = kilat_config::ConfigDir::new(tmp.path());
        std::fs::create_dir_all(tmp.path().join("themes")).unwrap();
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/themes/github-dark.json");
        std::fs::copy(fixture, tmp.path().join("themes/github-dark.json")).unwrap();
        let mut settings = Settings::default();
        settings.theme.name = "github-dark".into();
        let theme = load(&settings, Some(&dir));
        assert_eq!(theme.name, "GitHub Dark");
        assert!(highlight_theme(&theme).is_some());
    }

    #[test]
    fn bracket_colors_from_settings() {
        let mut settings = Settings::default();
        settings.theme.bracket_colors = vec!["#111111".into(), "#222222".into()];
        let theme = load(&settings, None);
        assert_eq!(theme.bracket_color(1).to_string(), "#222222");
    }
}
