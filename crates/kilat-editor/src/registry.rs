//! Daftarkan bahasa kilat-syntax (grammar + query Kilat) ke `LanguageRegistry`
//! gpui-component, supaya `CodeEditor` memakai highlight yang sama dengan
//! golden test.

use std::sync::Once;

use gpui_kit::SharedString;
use gpui_kit::component::highlighter::{LanguageConfig, LanguageRegistry};

/// Idempoten; aman dipanggil berkali-kali.
pub fn register_languages() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let registry = LanguageRegistry::singleton();
        for language in kilat_syntax::all_languages() {
            let Some(grammar) = language.grammar() else {
                continue;
            };
            let injects: Vec<SharedString> = language
                .injects
                .iter()
                .map(|name| SharedString::from(*name))
                .collect();
            let config = LanguageConfig::new(
                language.name,
                grammar,
                injects,
                language.highlights,
                language.injections,
                "",
            );
            registry.register(language.name, &config);
            for (alias, target) in kilat_syntax::language::ALIASES {
                if *target == language.name {
                    registry.register(alias, &config);
                }
            }
        }
        tracing::debug!("bahasa kilat-syntax terdaftar di LanguageRegistry");
    });
}
