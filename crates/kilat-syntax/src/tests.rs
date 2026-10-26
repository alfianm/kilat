use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

use super::*;

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

#[test]
fn every_id_has_entry() {
    for language in all_languages() {
        assert!(std::ptr::eq(language.id.language(), language));
    }
    let mut names: Vec<_> = all_languages().iter().map(|l| l.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all_languages().len(), "nama bahasa duplikat");
}

/// AC T4: `detect(path)` benar untuk semua ekstensi di tabel bahasa.
#[test]
fn detect_every_extension_and_file_name() {
    for language in all_languages() {
        for ext in language.extensions {
            let path = PathBuf::from(format!("/proj/src/file.{ext}"));
            assert_eq!(detect(&path), language.id, "{}", path.display());
            let upper = PathBuf::from(format!("/proj/FILE.{}", ext.to_uppercase()));
            assert_eq!(detect(&upper), language.id, "{}", upper.display());
        }
        for name in language.file_names {
            assert_eq!(detect(Path::new(name)), language.id, "{name}");
        }
    }
    assert_eq!(detect(Path::new("Makefile.unknown")), LanguageId::PlainText);
    assert_eq!(detect(Path::new("noext")), LanguageId::PlainText);
    assert_eq!(
        detect(Path::new(".rs")),
        LanguageId::PlainText,
        "dotfile bukan ekstensi"
    );
}

#[test]
fn detect_shebang() {
    let script = Path::new("bin/tool");
    assert_eq!(
        detect_with_first_line(script, "#!/usr/bin/env php"),
        LanguageId::Php
    );
    assert_eq!(
        detect_with_first_line(script, "#!/usr/bin/env -S deno run"),
        LanguageId::TypeScript
    );
    assert_eq!(
        detect_with_first_line(script, "no shebang"),
        LanguageId::PlainText
    );
    // Ekstensi menang atas shebang.
    assert_eq!(
        detect_with_first_line(Path::new("a.rs"), "#!/usr/bin/env php"),
        LanguageId::Rust
    );
}

#[test]
fn every_query_compiles() {
    for language in all_languages() {
        let Some(grammar) = language.grammar() else {
            continue;
        };
        for (kind, source) in [
            ("highlights", language.highlights),
            ("injections", language.injections),
            ("brackets", language.brackets),
        ] {
            if source
                .trim()
                .lines()
                .all(|l| l.trim().is_empty() || l.trim_start().starts_with(';'))
            {
                continue;
            }
            if let Err(err) = tree_sitter::Query::new(&grammar, source) {
                panic!("{} {kind}: {err}", language.name);
            }
        }
    }
}

#[test]
fn by_name_aliases() {
    assert_eq!(by_name("rs").map(|l| l.id), Some(LanguageId::Rust));
    assert_eq!(by_name("TS").map(|l| l.id), Some(LanguageId::TypeScript));
    assert_eq!(by_name("html").map(|l| l.id), Some(LanguageId::Html));
    assert!(by_name("cobol").is_none());
}

fn render_golden(id: LanguageId, source: &str, spans: &[Span]) -> String {
    let mut out = String::new();
    for span in spans {
        let text = &source[span.range.clone()];
        let mut shown: String = text.chars().take(40).collect();
        if shown.len() < text.len() {
            shown.push('…');
        }
        let scope = span.scope.map(Scope::name).unwrap_or("-");
        let _ = write!(
            out,
            "{}..{} {scope} @{}",
            span.range.start, span.range.end, span.capture
        );
        if span.language != id {
            let _ = write!(out, " [{}]", span.language.name());
        }
        let _ = writeln!(out, " {shown:?}");
    }
    out
}

/// AC T4: golden test span highlight per bahasa dari `tests/fixtures/<lang>/`.
/// Regenerasi: `KILAT_UPDATE_GOLDEN=1 cargo test -p kilat-syntax golden`.
#[test]
fn golden_spans_per_language() {
    let update = std::env::var_os("KILAT_UPDATE_GOLDEN").is_some();
    let mut checked = 0;
    let mut failures = Vec::new();
    for language in all_languages()
        .iter()
        .filter(|l| l.has_grammar() && !l.hidden)
    {
        let dir = fixtures_dir().join(language.name);
        let entries = fs::read_dir(&dir)
            .unwrap_or_else(|err| panic!("fixture {} tidak ada: {err}", dir.display()));
        let mut found = false;
        for entry in entries {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "golden") {
                continue;
            }
            found = true;
            assert_eq!(detect(&path), language.id, "{}", path.display());
            let source = fs::read_to_string(&path).unwrap();
            let spans = highlight(language.id, &source).unwrap();
            assert!(!spans.is_empty(), "{}: tidak ada span", path.display());
            let rendered = render_golden(language.id, &source, &spans);
            let golden_path = PathBuf::from(format!("{}.golden", path.display()));
            if update {
                fs::write(&golden_path, &rendered).unwrap();
            } else {
                let expected = fs::read_to_string(&golden_path).unwrap_or_default();
                if expected != rendered {
                    failures.push(golden_path.display().to_string());
                }
            }
            checked += 1;
        }
        assert!(found, "tidak ada fixture untuk {}", language.name);
    }
    assert!(
        failures.is_empty(),
        "golden berbeda (jalankan dengan KILAT_UPDATE_GOLDEN=1 lalu review diff): {failures:?}"
    );
    assert!(checked >= 18, "hanya {checked} fixture");
}

fn scope_of(spans: &[Span], source: &str, needle: &str) -> Option<(Option<Scope>, LanguageId)> {
    let start = source.find(needle)?;
    spans
        .iter()
        .find(|span| span.range.start <= start && start < span.range.end)
        .map(|span| (span.scope, span.language))
}

#[test]
fn rust_tokens_get_expected_scopes() {
    let source = fs::read_to_string(fixtures_dir().join("rust/sample.rs")).unwrap();
    let spans = highlight(LanguageId::Rust, &source).unwrap();
    let scope = |needle| scope_of(&spans, &source, needle).and_then(|(s, _)| s);
    assert_eq!(scope("fn main"), Some(Scope::Keyword));
    assert_eq!(scope("HashMap<String"), Some(Scope::Type));
    assert_eq!(scope("\"dewasa\""), Some(Scope::String));
    assert_eq!(scope("// komentar"), Some(Scope::Comment));
    assert_eq!(scope("42;"), Some(Scope::Constant));
    assert_eq!(scope("greet(&self)"), Some(Scope::Function));
    // Kurung di dalam komentar/string tidak punya span sendiri.
    let paren_in_comment = source.find("(bukan kurung)").unwrap();
    let covering: Vec<_> = spans
        .iter()
        .filter(|s| s.range.contains(&paren_in_comment))
        .collect();
    assert_eq!(covering.len(), 1);
    assert_eq!(covering[0].scope, Some(Scope::Comment));
}

#[test]
fn php_text_is_injected_as_html() {
    let source = fs::read_to_string(fixtures_dir().join("php/sample.php")).unwrap();
    let spans = highlight(LanguageId::Php, &source).unwrap();
    assert_eq!(
        scope_of(&spans, &source, "body class"),
        Some((Some(Scope::Tag), LanguageId::Html))
    );
    assert_eq!(
        scope_of(&spans, &source, "footer"),
        Some((Some(Scope::String), LanguageId::Html))
    );
    assert_eq!(
        scope_of(&spans, &source, "function index"),
        Some((Some(Scope::Keyword), LanguageId::Php))
    );
}

#[test]
fn plain_text_has_no_spans() {
    assert!(
        highlight(LanguageId::PlainText, "fn main() {}")
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        parse(LanguageId::PlainText, "x"),
        Err(SyntaxError::NoGrammar(_))
    ));
}

#[test]
fn broken_source_still_highlights() {
    let spans = highlight(LanguageId::Rust, "fn ( { let x = \"tidak ditutup").unwrap();
    assert!(!spans.is_empty());
    let spans = highlight(LanguageId::Json, "").unwrap();
    assert!(spans.is_empty());
}

/// AC T8: file Blade: PHP, HTML, dan JS di `<script>` berwarna sesuai
/// bahasanya masing-masing.
#[test]
fn blade_injects_php_html_and_js() {
    let source = fs::read_to_string(fixtures_dir().join("blade/sample.blade.php")).unwrap();
    let spans = highlight(LanguageId::Blade, &source).unwrap();
    assert_eq!(
        scope_of(&spans, &source, "div class"),
        Some((Some(Scope::Tag), LanguageId::Blade)),
        "HTML"
    );
    assert_eq!(
        scope_of(&spans, &source, "isEmpty"),
        Some((Some(Scope::Property), LanguageId::PhpOnly)),
        "PHP di @if"
    );
    assert_eq!(
        scope_of(&spans, &source, "item->name"),
        Some((Some(Scope::Variable), LanguageId::PhpOnly)),
        "PHP di {{ }}"
    );
    assert_eq!(
        scope_of(&spans, &source, "const total"),
        Some((Some(Scope::Keyword), LanguageId::JavaScript)),
        "JS di <script>"
    );
    assert_eq!(
        scope_of(&spans, &source, "@foreach"),
        Some((Some(Scope::Keyword), LanguageId::Blade))
    );
}

/// AC T8: Vue SFC: template, script TS, dan style berwarna sesuai bahasanya.
#[test]
fn vue_injects_typescript_and_css() {
    let source = fs::read_to_string(fixtures_dir().join("vue/sample.vue")).unwrap();
    let spans = highlight(LanguageId::Vue, &source).unwrap();
    assert_eq!(
        scope_of(&spans, &source, "div class"),
        Some((Some(Scope::Tag), LanguageId::Vue)),
        "template"
    );
    assert_eq!(
        scope_of(&spans, &source, "v-if"),
        Some((Some(Scope::Keyword), LanguageId::Vue))
    );
    assert_eq!(
        scope_of(&spans, &source, "const count"),
        Some((Some(Scope::Keyword), LanguageId::TypeScript)),
        "script lang=ts"
    );
    assert_eq!(
        scope_of(&spans, &source, "toUpperCase").map(|(_, lang)| lang),
        Some(LanguageId::TypeScript),
        "ekspresi template"
    );
    let style = source.find("display").unwrap();
    assert!(
        spans
            .iter()
            .any(|s| s.range.contains(&style) && s.language == LanguageId::Css),
        "style → CSS"
    );
}

#[test]
fn markdown_code_fence_is_injected() {
    let source = fs::read_to_string(fixtures_dir().join("markdown/sample.md")).unwrap();
    let spans = highlight(LanguageId::Markdown, &source).unwrap();
    assert_eq!(
        scope_of(&spans, &source, "fn main"),
        Some((Some(Scope::Keyword), LanguageId::Rust))
    );
    assert_eq!(
        scope_of(&spans, &source, "Judul Utama").map(|(scope, _)| scope),
        Some(Some(Scope::Tag))
    );
}

#[test]
fn every_language_detects_from_fixture_names() {
    for (path, id) in [
        ("x.blade.php", LanguageId::Blade),
        ("x.php", LanguageId::Php),
        ("Dockerfile", LanguageId::Dockerfile),
        ("Dockerfile.dev", LanguageId::Dockerfile),
        ("app.vue", LanguageId::Vue),
        ("Cargo.lock", LanguageId::Toml),
        (".zshrc", LanguageId::Shell),
        ("README.md", LanguageId::Markdown),
        ("x.yml", LanguageId::Yaml),
        ("x.jsx", LanguageId::JavaScript),
    ] {
        assert_eq!(detect(Path::new(path)), id, "{path}");
    }
    assert_eq!(
        detect_with_first_line(Path::new("bin/run"), "#!/usr/bin/env python3"),
        LanguageId::Python
    );
    assert_eq!(
        detect_with_first_line(Path::new("bin/run"), "#!/bin/bash"),
        LanguageId::Shell
    );
    assert_eq!(by_name("sh").map(|l| l.id), Some(LanguageId::Shell));
    assert_eq!(by_name("js").map(|l| l.id), Some(LanguageId::JavaScript));
}

/// Highlight per rentang dari snapshot = potongan highlight penuh, dan parse
/// inkremental setelah edit menghasilkan warna yang sama dengan parse baru.
#[test]
fn snapshot_range_matches_full_highlight_and_incremental_parse() {
    let source = fs::read_to_string(fixtures_dir().join("rust/sample.rs")).unwrap();
    let full = highlight(LanguageId::Rust, &source).unwrap();
    let snapshot = SyntaxSnapshot::parse(LanguageId::Rust, &source, None).unwrap();
    let window = 120..400;
    let partial = snapshot.highlight_range(&source, window.clone());
    let expected: Vec<_> = full
        .iter()
        .filter(|span| span.range.start < window.end && span.range.end > window.start)
        .map(|span| {
            (
                span.range.start.max(window.start)..span.range.end.min(window.end),
                span.capture.clone(),
            )
        })
        .collect();
    let got: Vec<_> = partial
        .iter()
        .map(|span| (span.range.clone(), span.capture.clone()))
        .collect();
    assert_eq!(got, expected);

    // Sisipkan teks lalu parse inkremental.
    let insert_at = source.find("fn main").unwrap();
    let inserted = "fn baru() {}\n";
    let mut edited = source.clone();
    edited.insert_str(insert_at, inserted);
    let mut previous = snapshot.clone();
    let row = source[..insert_at].matches('\n').count();
    previous.edit(&InputEdit {
        start_byte: insert_at,
        old_end_byte: insert_at,
        new_end_byte: insert_at + inserted.len(),
        start_position: Point::new(row, 0),
        old_end_position: Point::new(row, 0),
        new_end_position: Point::new(row + 1, 0),
    });
    let incremental = SyntaxSnapshot::parse(LanguageId::Rust, &edited, Some(&previous)).unwrap();
    let fresh = SyntaxSnapshot::parse(LanguageId::Rust, &edited, None).unwrap();
    let all = 0..edited.len();
    assert_eq!(
        incremental.highlight_range(&edited, all.clone()),
        fresh.highlight_range(&edited, all)
    );
}
