//! Tanda bahasa di depan nama file: 1–2 karakter khas bahasanya, berwarna
//! scope sintaks tema (daftarnya di `docs/PLAN.md`, bagian "Arah baru").

use kilat_syntax::{LanguageId, Scope};
use kilat_theme::{Rgba, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageMark {
    pub text: &'static str,
    pub color: Rgba,
}

pub fn language_mark(language: LanguageId, theme: &Theme) -> LanguageMark {
    let (text, color) = match language {
        LanguageId::Php | LanguageId::PhpOnly => ("$", theme.color(Scope::Keyword)),
        LanguageId::Blade => ("@", theme.color(Scope::Tag)),
        LanguageId::Rust => ("&", theme.color(Scope::Constant)),
        LanguageId::Python => (">>", theme.color(Scope::Type)),
        LanguageId::Go => (":=", theme.color(Scope::Operator)),
        LanguageId::TypeScript => ("TS", theme.color(Scope::Function)),
        LanguageId::Tsx => ("<>", theme.color(Scope::Function)),
        LanguageId::JavaScript => ("JS", theme.color(Scope::Type)),
        LanguageId::Vue => ("V", theme.color(Scope::String)),
        LanguageId::Html => ("</", theme.color(Scope::Tag)),
        LanguageId::Css => ("::", theme.color(Scope::Function)),
        LanguageId::Json => ("{}", theme.color(Scope::Type)),
        LanguageId::Yaml => (":", theme.color(Scope::Operator)),
        LanguageId::Toml => ("[]", theme.color(Scope::Constant)),
        LanguageId::Sql => ("%", theme.color(Scope::Keyword)),
        LanguageId::Shell => (">_", theme.color(Scope::String)),
        LanguageId::Dockerfile => ("≡", theme.color(Scope::Function)),
        LanguageId::Markdown | LanguageId::MarkdownInline => ("#", theme.colors.foreground),
        LanguageId::PlainText => ("*", theme.colors.muted),
    };
    LanguageMark { text, color }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, path::Path};

    use kilat_syntax::{detect, language};
    use kilat_theme::{DEFAULT_THEME, Theme};

    use super::language_mark;

    /// Satu file per bahasa dengan tanda dan warnanya di Kilat Dark.
    const EXPECTED: [(&str, &str, &str); 19] = [
        ("a.php", "$", "#C678DD"),
        ("a.blade.php", "@", "#E06C75"),
        ("a.rs", "&", "#D19A66"),
        ("a.py", ">>", "#E5C07B"),
        ("a.go", ":=", "#56B6C2"),
        ("a.ts", "TS", "#61AFEF"),
        ("a.tsx", "<>", "#61AFEF"),
        ("a.js", "JS", "#E5C07B"),
        ("a.vue", "V", "#98C379"),
        ("a.html", "</", "#E06C75"),
        ("a.css", "::", "#61AFEF"),
        ("a.json", "{}", "#E5C07B"),
        ("a.yaml", ":", "#56B6C2"),
        ("a.toml", "[]", "#D19A66"),
        ("a.sql", "%", "#C678DD"),
        ("a.sh", ">_", "#98C379"),
        ("Dockerfile", "≡", "#61AFEF"),
        ("a.md", "#", "#ABB2BF"),
        ("a.txt", "*", "#9AA1AE"),
    ];

    /// AC T22: setiap bahasa terdaftar punya tanda sendiri, 1–2 karakter.
    #[test]
    fn every_language_has_the_agreed_mark() {
        let theme = Theme::builtin(DEFAULT_THEME).unwrap();
        for (file, text, color) in EXPECTED {
            let mark = language_mark(detect(Path::new(file)), &theme);
            assert_eq!(mark.text, text, "{file}");
            assert_eq!(mark.color.to_string(), color, "{file}");
            assert!((1..=2).contains(&text.chars().count()), "{file}");
        }
        let texts = HashSet::from(EXPECTED.map(|(_, text, _)| text));
        assert_eq!(texts.len(), EXPECTED.len(), "tanda tidak boleh kembar");

        let listed = HashSet::from(EXPECTED.map(|(file, ..)| detect(Path::new(file))));
        for language in language::all().iter().filter(|language| !language.hidden) {
            assert!(
                listed.contains(&language.id),
                "{} belum ada di daftar",
                language.name
            );
        }
    }
}
