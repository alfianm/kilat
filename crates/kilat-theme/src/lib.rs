//! `kilat-theme`: format tema TOML Kilat dan tema bawaan "Kilat Dark".
//!
//! Tema berisi warna UI (background, foreground, selection, cursor, ...),
//! satu warna per scope token (lihat `kilat_syntax::Scope`), dan warna kurung
//! bergilir untuk bracket pair colorization.

mod vscode;

use std::{collections::BTreeMap, fmt, str::FromStr};

use kilat_syntax::Scope;
use serde::Deserialize;

pub use vscode::import_vscode;

/// Tema bawaan: `(nama, isi TOML)`.
pub const BUILTIN_THEMES: &[(&str, &str)] =
    &[("kilat-dark", include_str!("../themes/kilat-dark.toml"))];

pub const DEFAULT_THEME: &str = "kilat-dark";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ThemeError {
    #[error("tema `{0}` tidak dikenal")]
    Unknown(String),
    #[error("tema tidak valid: {0}")]
    Parse(String),
    #[error("warna `{value}` untuk {field} tidak valid (format #RRGGBB atau #RRGGBBAA)")]
    Color { field: String, value: String },
    #[error("scope `{0}` tidak dikenal di [syntax]")]
    UnknownScope(String),
}

/// Warna RGBA 8-bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    /// `0xRRGGBBAA`.
    pub fn to_u32(self) -> u32 {
        u32::from_be_bytes([self.r, self.g, self.b, self.a])
    }
}

impl FromStr for Rgba {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let hex = text.trim().strip_prefix('#').ok_or(())?;
        let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2).ok_or(())?, 16).map_err(|_| ());
        let nibble = |i: usize| {
            let v = u8::from_str_radix(hex.get(i..i + 1).ok_or(())?, 16).map_err(|_| ())?;
            Ok::<u8, ()>(v * 17)
        };
        match hex.len() {
            3 => Ok(Self {
                r: nibble(0)?,
                g: nibble(1)?,
                b: nibble(2)?,
                a: 255,
            }),
            6 => Ok(Self {
                r: byte(0)?,
                g: byte(2)?,
                b: byte(4)?,
                a: 255,
            }),
            8 => Ok(Self {
                r: byte(0)?,
                g: byte(2)?,
                b: byte(4)?,
                a: byte(6)?,
            }),
            _ => Err(()),
        }
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.a == 255 {
            write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            write!(
                f,
                "#{:02X}{:02X}{:02X}{:02X}",
                self.r, self.g, self.b, self.a
            )
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Dark,
    Light,
}

/// Warna UI editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiColors {
    pub background: Rgba,
    pub foreground: Rgba,
    pub selection: Rgba,
    pub cursor: Rgba,
    pub line_highlight: Rgba,
    pub gutter: Rgba,
    pub gutter_active: Rgba,
    pub sidebar: Rgba,
    pub border: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    /// Nama file aktif dan judul.
    pub strong: Rgba,
    /// Latar baris aktif di sidebar.
    pub row_active: Rgba,
    /// Latar baris di bawah pointer.
    pub row_hover: Rgba,
    /// Latar baris terpilih di palet dan latar pemberitahuan.
    pub raised: Rgba,
    /// Garis tepi kolom isian.
    pub field_border: Rgba,
    /// Latar hasil pencarian yang tidak aktif; namanya `match` di file tema.
    pub match_background: Rgba,
    /// Tulisan di atas `match_background`.
    pub match_text: Rgba,
    /// Garis indentasi di tree.
    pub guide: Rgba,
    pub error: Rgba,
    pub warning: Rgba,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub name: String,
    pub appearance: Appearance,
    pub colors: UiColors,
    /// Scope tanpa warna jatuh ke `colors.foreground`.
    pub syntax: BTreeMap<Scope, Rgba>,
    /// Warna kurung bergilir: `brackets[depth % len]`.
    pub brackets: Vec<Rgba>,
    pub unmatched_bracket: Rgba,
}

impl Theme {
    /// Warna untuk `scope`, dengan fallback ke foreground.
    pub fn color(&self, scope: Scope) -> Rgba {
        self.syntax
            .get(&scope)
            .copied()
            .unwrap_or(self.colors.foreground)
    }

    /// Warna tulisan di atas `accent`: `sidebar`, atau `foreground` kalau itu
    /// lebih kontras (tema VS Code dengan aksen gelap). Aksen yang tembus
    /// pandang dinilai seperti yang terlihat di atas `background`.
    pub fn on_accent(&self) -> Rgba {
        let UiColors {
            background,
            accent,
            sidebar,
            foreground,
            ..
        } = self.colors;
        let accent = over(accent, background);
        if contrast(sidebar, accent) >= contrast(foreground, accent) {
            sidebar
        } else {
            foreground
        }
    }

    /// Warna kurung untuk kedalaman `depth` (0-based).
    pub fn bracket_color(&self, depth: usize) -> Rgba {
        if self.brackets.is_empty() {
            return self.colors.foreground;
        }
        self.brackets[depth % self.brackets.len()]
    }

    /// Tema bawaan berdasarkan nama.
    pub fn builtin(name: &str) -> Result<Self, ThemeError> {
        let (_, source) = BUILTIN_THEMES
            .iter()
            .find(|(builtin, _)| *builtin == name)
            .ok_or_else(|| ThemeError::Unknown(name.to_string()))?;
        Self::parse(source)
    }

    /// Parse tema dari TOML.
    pub fn parse(source: &str) -> Result<Self, ThemeError> {
        let file: ThemeFile =
            toml::from_str(source).map_err(|err| ThemeError::Parse(err.to_string()))?;
        file.resolve()
    }

    /// Ganti warna kurung (dari `settings.toml` `theme.bracket_colors`).
    pub fn with_bracket_colors(mut self, colors: &[String]) -> Result<Self, ThemeError> {
        let parsed = colors
            .iter()
            .map(|value| color("brackets.colors", value))
            .collect::<Result<Vec<_>, _>>()?;
        if !parsed.is_empty() {
            self.brackets = parsed;
        }
        Ok(self)
    }
}

/// Warna yang terlihat saat `top` dilukis di atas `bottom`.
fn over(top: Rgba, bottom: Rgba) -> Rgba {
    let alpha = f32::from(top.a) / 255.0;
    let mix = |top: u8, bottom: u8| {
        (f32::from(top) * alpha + f32::from(bottom) * (1.0 - alpha)).round() as u8
    };
    Rgba {
        r: mix(top.r, bottom.r),
        g: mix(top.g, bottom.g),
        b: mix(top.b, bottom.b),
        a: 255,
    }
}

/// Rasio kontras WCAG antara dua warna tanpa alpha.
fn contrast(a: Rgba, b: Rgba) -> f32 {
    let luminance = |color: Rgba| {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    name: String,
    #[serde(default = "default_appearance")]
    appearance: String,
    colors: ColorsFile,
    #[serde(default)]
    syntax: BTreeMap<String, String>,
    #[serde(default)]
    brackets: BracketsFile,
}

fn default_appearance() -> String {
    "dark".to_string()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorsFile {
    background: String,
    foreground: String,
    selection: String,
    cursor: String,
    line_highlight: Option<String>,
    gutter: Option<String>,
    gutter_active: Option<String>,
    sidebar: Option<String>,
    border: Option<String>,
    muted: Option<String>,
    accent: Option<String>,
    strong: Option<String>,
    row_active: Option<String>,
    row_hover: Option<String>,
    raised: Option<String>,
    field_border: Option<String>,
    #[serde(rename = "match")]
    match_background: Option<String>,
    match_text: Option<String>,
    guide: Option<String>,
    error: Option<String>,
    warning: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct BracketsFile {
    #[serde(default)]
    colors: Vec<String>,
    unmatched: Option<String>,
}

fn color(field: &str, value: &str) -> Result<Rgba, ThemeError> {
    value.parse().map_err(|_| ThemeError::Color {
        field: field.to_string(),
        value: value.to_string(),
    })
}

fn optional(field: &str, value: Option<&String>, fallback: Rgba) -> Result<Rgba, ThemeError> {
    value.map_or(Ok(fallback), |value| color(field, value))
}

impl ThemeFile {
    fn resolve(self) -> Result<Theme, ThemeError> {
        let appearance = match self.appearance.as_str() {
            "dark" => Appearance::Dark,
            "light" => Appearance::Light,
            other => {
                return Err(ThemeError::Parse(format!(
                    "appearance `{other}` (harus dark atau light)"
                )));
            }
        };
        let c = &self.colors;
        let background = color("colors.background", &c.background)?;
        let foreground = color("colors.foreground", &c.foreground)?;
        let selection = color("colors.selection", &c.selection)?;
        let line_highlight = optional(
            "colors.line_highlight",
            c.line_highlight.as_ref(),
            background,
        )?;
        let border = optional("colors.border", c.border.as_ref(), background)?;
        let muted = optional("colors.muted", c.muted.as_ref(), foreground)?;
        let colors = UiColors {
            background,
            foreground,
            selection,
            cursor: color("colors.cursor", &c.cursor)?,
            line_highlight,
            gutter: optional("colors.gutter", c.gutter.as_ref(), muted)?,
            gutter_active: optional("colors.gutter_active", c.gutter_active.as_ref(), foreground)?,
            sidebar: optional("colors.sidebar", c.sidebar.as_ref(), background)?,
            border,
            muted,
            accent: optional("colors.accent", c.accent.as_ref(), foreground)?,
            strong: optional("colors.strong", c.strong.as_ref(), foreground)?,
            row_active: optional("colors.row_active", c.row_active.as_ref(), selection)?,
            row_hover: optional("colors.row_hover", c.row_hover.as_ref(), line_highlight)?,
            raised: optional("colors.raised", c.raised.as_ref(), selection)?,
            field_border: optional("colors.field_border", c.field_border.as_ref(), muted)?,
            match_background: optional("colors.match", c.match_background.as_ref(), selection)?,
            match_text: optional("colors.match_text", c.match_text.as_ref(), foreground)?,
            guide: optional("colors.guide", c.guide.as_ref(), border)?,
            error: optional("colors.error", c.error.as_ref(), foreground)?,
            warning: optional("colors.warning", c.warning.as_ref(), foreground)?,
        };

        let mut syntax = BTreeMap::new();
        for (name, value) in &self.syntax {
            let scope = Scope::ALL
                .into_iter()
                .find(|scope| scope.name() == name)
                .ok_or_else(|| ThemeError::UnknownScope(name.clone()))?;
            syntax.insert(scope, color(&format!("syntax.{name}"), value)?);
        }

        let brackets = self
            .brackets
            .colors
            .iter()
            .map(|value| color("brackets.colors", value))
            .collect::<Result<Vec<_>, _>>()?;
        let unmatched_bracket = optional(
            "brackets.unmatched",
            self.brackets.unmatched.as_ref(),
            colors.error,
        )?;

        Ok(Theme {
            name: self.name,
            appearance,
            colors,
            syntax,
            brackets,
            unmatched_bracket,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_kilat_dark_is_complete() {
        let theme = Theme::builtin(DEFAULT_THEME).unwrap();
        assert_eq!(theme.name, "kilat-dark");
        assert_eq!(theme.appearance, Appearance::Dark);
        for scope in Scope::ALL {
            assert!(
                theme.syntax.contains_key(&scope),
                "scope {scope:?} tanpa warna"
            );
        }
        let brackets: Vec<String> = theme.brackets.iter().map(ToString::to_string).collect();
        assert_eq!(brackets, ["#FFD700", "#DA70D6", "#179FFF"]);
        assert_eq!(theme.bracket_color(0).to_string(), "#FFD700");
        assert_eq!(theme.bracket_color(4).to_string(), "#DA70D6");
        assert_eq!(theme.colors.background.to_string(), "#282C34");
    }

    /// AC T21: warna yang disepakati di `docs/PLAN.md`, bagian "Arah baru".
    #[test]
    fn kilat_dark_has_the_agreed_ui_colors() {
        let c = Theme::builtin(DEFAULT_THEME).unwrap().colors;
        for (name, color, expected) in [
            ("sidebar", c.sidebar, "#1B1E24"),
            ("muted", c.muted, "#9AA1AE"),
            ("gutter", c.gutter, "#8C94A3"),
            ("gutter_active", c.gutter_active, "#E6EAF2"),
            ("accent", c.accent, "#D6E4FF"),
            ("strong", c.strong, "#E6EAF2"),
            ("row_active", c.row_active, "#23272F"),
            ("row_hover", c.row_hover, "#262A32"),
            ("raised", c.raised, "#3A404D"),
            ("field_border", c.field_border, "#747C91"),
            ("match", c.match_background, "#434A59"),
            ("match_text", c.match_text, "#F0F2F5"),
            ("guide", c.guide, "#343A45"),
        ] {
            assert_eq!(color.to_string(), expected, "{name}");
        }
    }

    /// AC T21: tulisan antarmuka minimal 4,5:1; garis kolom isian dan tanda
    /// bahasa minimal 3:1.
    #[test]
    fn kilat_dark_ui_has_enough_contrast() {
        let theme = Theme::builtin(DEFAULT_THEME).unwrap();
        let c = &theme.colors;
        let mut pairs = vec![
            // `muted` hanya 4,0:1 di atas `raised`, jadi tidak dipakai di sana.
            ("foreground di raised", c.foreground, c.raised, 4.5),
            ("strong di raised", c.strong, c.raised, 4.5),
            ("gutter", c.gutter, c.background, 4.5),
            ("gutter_active", c.gutter_active, c.line_highlight, 4.5),
            ("match_text", c.match_text, c.match_background, 4.5),
            ("tulisan di accent", c.sidebar, c.accent, 4.5),
            ("error", c.error, c.sidebar, 4.5),
        ];
        for surface in [c.background, c.sidebar, c.row_active, c.row_hover] {
            pairs.extend([
                ("foreground", c.foreground, surface, 4.5),
                ("strong", c.strong, surface, 4.5),
                ("muted", c.muted, surface, 4.5),
                ("field_border", c.field_border, surface, 3.0),
            ]);
            pairs.extend(
                [
                    Scope::Keyword,
                    Scope::Tag,
                    Scope::Constant,
                    Scope::Type,
                    Scope::Operator,
                    Scope::Function,
                    Scope::String,
                ]
                .map(|mark| (mark.name(), theme.color(mark), surface, 3.0)),
            );
        }
        for (name, color, surface, minimum) in pairs {
            let ratio = contrast(color, surface);
            assert!(
                ratio >= minimum,
                "{name}: {color} di atas {surface} hanya {ratio:.2}:1"
            );
        }
    }

    /// AC T21: tema yang belum mengenal warna baru tetap terbaca, dan warna
    /// barunya diambil dari warna lain di tema itu.
    #[test]
    fn new_ui_colors_fall_back_within_the_theme() {
        let old_toml = r##"
            name = "tema-lama"
            [colors]
            background = "#000001"
            foreground = "#000002"
            selection = "#000003"
            cursor = "#000004"
            line_highlight = "#000005"
            border = "#000006"
            muted = "#000007"
        "##;
        let one_dark_pro = include_str!("../../../tests/fixtures/themes/one-dark-pro.json");
        let github_dark = include_str!("../../../tests/fixtures/themes/github-dark.json");
        let old = Theme::parse(old_toml).unwrap();
        assert_eq!(old.colors.gutter, old.colors.muted);
        for theme in [
            old,
            import_vscode(one_dark_pro, "x").unwrap(),
            import_vscode(github_dark, "x").unwrap(),
        ] {
            let c = &theme.colors;
            for (name, color, fallback) in [
                ("strong", c.strong, c.foreground),
                ("row_active", c.row_active, c.selection),
                ("row_hover", c.row_hover, c.line_highlight),
                ("raised", c.raised, c.selection),
                ("field_border", c.field_border, c.muted),
                ("match", c.match_background, c.selection),
                ("match_text", c.match_text, c.foreground),
                ("guide", c.guide, c.border),
            ] {
                assert_eq!(color, fallback, "{name} di tema {}", theme.name);
            }
        }
    }

    /// AC T22: tema VS Code tanpa `editor.selectionBackground` memakai warna
    /// bawaan VS Code, supaya nama di baris aktif tetap terbaca.
    #[test]
    fn vscode_themes_without_a_selection_color_stay_readable() {
        for (kind, text, selection) in [
            ("dark", "#D4D4D4", "#264F78"),
            ("light", "#333333", "#ADD6FF"),
        ] {
            let source =
                format!(r##"{{"type": "{kind}", "colors": {{"editor.foreground": "{text}"}}}}"##);
            let colors = import_vscode(&source, "x").unwrap().colors;
            assert_eq!(colors.selection.to_string(), selection, "{kind}");
            let ratio = contrast(colors.strong, colors.row_active);
            assert!(ratio >= 4.5, "{kind}: {ratio:.2}:1");
        }
    }

    /// AC T23: tulisan di tanda menyala tetap terbaca di tema VS Code.
    #[test]
    fn text_on_accent_uses_the_more_readable_color() {
        let kilat = Theme::builtin("kilat-dark").unwrap();
        assert_eq!(kilat.on_accent(), kilat.colors.sidebar);
        // Warna GitHub Dark: `sidebar` di atas aksennya hanya 2,4:1.
        let source = r##"{"type": "dark", "colors": {
            "editor.foreground": "#E1E4E8",
            "sideBar.background": "#1F2428",
            "focusBorder": "#1158C7"
        }}"##;
        let github = import_vscode(source, "x").unwrap();
        assert_eq!(github.on_accent(), github.colors.foreground);
    }

    /// AC T23: aksen tembus pandang dinilai seperti yang terlihat, dan yang
    /// transparan penuh diganti supaya tandanya tetap menyala.
    #[test]
    fn translucent_accents_keep_the_mark_readable() {
        let theme = |focus: &str| {
            let source = format!(
                r##"{{"type": "dark", "colors": {{
                    "editor.background": "#1E1E1E",
                    "editor.foreground": "#D4D4D4",
                    "textLink.foreground": "#3794FF",
                    "focusBorder": "{focus}"
                }}}}"##
            );
            import_vscode(&source, "x").unwrap()
        };
        let faint = theme("#FFFFFF40");
        assert_eq!(faint.on_accent(), faint.colors.foreground);
        assert_eq!(theme("#FFFFFF00").colors.accent.to_string(), "#3794FF");
    }

    #[test]
    fn colors_parse() {
        assert_eq!(
            "#fff".parse::<Rgba>(),
            Ok(Rgba {
                r: 255,
                g: 255,
                b: 255,
                a: 255
            })
        );
        assert_eq!(
            "#11223344".parse::<Rgba>().map(Rgba::to_u32),
            Ok(0x1122_3344)
        );
        assert!("123456".parse::<Rgba>().is_err());
        assert!("#12345".parse::<Rgba>().is_err());
        assert!("#GG0000".parse::<Rgba>().is_err());
    }

    #[test]
    fn minimal_theme_uses_fallbacks() {
        let theme = Theme::parse(
            "name = \"x\"\n[colors]\nbackground = \"#000000\"\nforeground = \"#FFFFFF\"\nselection = \"#333333\"\ncursor = \"#FF0000\"\n",
        )
        .unwrap();
        assert_eq!(theme.color(Scope::Keyword).to_string(), "#FFFFFF");
        assert_eq!(theme.bracket_color(3).to_string(), "#FFFFFF");
        assert_eq!(theme.colors.sidebar.to_string(), "#000000");
    }

    #[test]
    fn invalid_themes_are_rejected() {
        assert_eq!(
            Theme::builtin("tidak-ada"),
            Err(ThemeError::Unknown("tidak-ada".into()))
        );
        let base = "name = \"x\"\n[colors]\nbackground = \"#000000\"\nforeground = \"#FFFFFF\"\nselection = \"#333333\"\ncursor = \"#FF0000\"\n";
        assert!(matches!(
            Theme::parse(&format!("{base}[syntax]\nkeyword = \"ungu\"\n")),
            Err(ThemeError::Color { .. })
        ));
        assert!(matches!(
            Theme::parse(&format!("{base}[syntax]\nterbang = \"#FFFFFF\"\n")),
            Err(ThemeError::UnknownScope(_))
        ));
        assert!(matches!(
            Theme::parse("name = 1"),
            Err(ThemeError::Parse(_))
        ));
    }

    #[test]
    fn bracket_override_from_settings() {
        let theme = Theme::builtin(DEFAULT_THEME)
            .unwrap()
            .with_bracket_colors(&["#010203".into(), "#040506".into()])
            .unwrap();
        assert_eq!(theme.bracket_color(1).to_string(), "#040506");
        assert!(
            Theme::builtin(DEFAULT_THEME)
                .unwrap()
                .with_bracket_colors(&["x".into()])
                .is_err()
        );
    }
}
