//! Font editor dari `settings.toml`, dengan fallback kalau tidak terpasang.

use gpui_kit::component::Theme;
use gpui_kit::*;
use kilat_config::settings::{EditorSettings, FALLBACK_FONT_FAMILY};

/// Terapkan ukuran font segera; cek ketersediaan family di background
/// (enumerasi font sistem cukup mahal) lalu pasang family atau fallback.
pub fn apply_editor_font(settings: &EditorSettings, cx: &mut App) {
    let size = settings.font_size;
    Theme::update(cx, |theme| theme.mono_font_size = px(size));

    let wanted = settings.font_family.clone();
    let text_system = cx.text_system().clone();
    let lookup = cx.background_executor().spawn(async move {
        let names = text_system.all_font_names();
        choose_family(&wanted, &names)
    });
    cx.spawn(async move |cx| {
        let family = lookup.await;
        tracing::info!(family, "font editor");
        cx.update(|cx| Theme::update(cx, |theme| theme.mono_font_family = family.into()));
    })
    .detach();
}

/// Family yang diminta kalau ada di daftar font sistem, selain itu Menlo.
fn choose_family(wanted: &str, installed: &[String]) -> String {
    installed
        .iter()
        .find(|name| name.eq_ignore_ascii_case(wanted))
        .cloned()
        .unwrap_or_else(|| FALLBACK_FONT_FAMILY.to_string())
}

#[cfg(test)]
mod tests {
    use super::choose_family;

    #[test]
    fn falls_back_to_menlo() {
        let installed = vec!["Menlo".to_string(), "JetBrains Mono".to_string()];
        assert_eq!(
            choose_family("jetbrains mono", &installed),
            "JetBrains Mono"
        );
        assert_eq!(choose_family("Fira Code", &installed), "Menlo");
        assert_eq!(choose_family("Fira Code", &[]), "Menlo");
    }
}
