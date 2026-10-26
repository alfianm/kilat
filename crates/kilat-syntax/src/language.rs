//! Registry bahasa: grammar statis, query, ekstensi, komentar.

use std::path::Path;

/// Identitas bahasa yang dikenal Kilat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LanguageId {
    Rust,
    TypeScript,
    Tsx,
    Php,
    Html,
    Json,
    PlainText,
}

/// Deskripsi satu bahasa. Semua data statis; grammar di-link ke binary.
pub struct Language {
    pub id: LanguageId,
    /// Nama registry (juga dipakai `#set! injection.language` dan
    /// `LanguageRegistry` gpui-component).
    pub name: &'static str,
    pub display_name: &'static str,
    /// Ekstensi tanpa titik. Ekstensi majemuk (`blade.php`) dicek lebih dulu.
    pub extensions: &'static [&'static str],
    /// Nama file persis (`Dockerfile`).
    pub file_names: &'static [&'static str],
    /// Interpreter di shebang (`#!/usr/bin/env node` → `node`).
    pub interpreters: &'static [&'static str],
    pub line_comment: Option<&'static str>,
    pub block_comment: Option<(&'static str, &'static str)>,
    grammar: Option<fn() -> tree_sitter::Language>,
    pub highlights: &'static str,
    pub injections: &'static str,
    pub brackets: &'static str,
    /// Nama bahasa yang bisa di-inject oleh bahasa ini (untuk registrasi).
    pub injects: &'static [&'static str],
}

impl Language {
    /// Grammar tree-sitter; `None` untuk plain text.
    pub fn grammar(&self) -> Option<tree_sitter::Language> {
        self.grammar.map(|f| f())
    }

    pub fn has_grammar(&self) -> bool {
        self.grammar.is_some()
    }
}

const BRACKETS_DEFAULT: &str = include_str!("../queries/common/brackets.scm");

static LANGUAGES: &[Language] = &[
    Language {
        id: LanguageId::Rust,
        name: "rust",
        display_name: "Rust",
        extensions: &["rs"],
        file_names: &[],
        interpreters: &[],
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_rust::LANGUAGE.into()),
        highlights: include_str!("../queries/rust/highlights.scm"),
        injections: include_str!("../queries/rust/injections.scm"),
        brackets: include_str!("../queries/rust/brackets.scm"),
        injects: &["rust"],
    },
    Language {
        id: LanguageId::TypeScript,
        name: "typescript",
        display_name: "TypeScript",
        extensions: &["ts", "mts", "cts"],
        file_names: &[],
        interpreters: &["ts-node", "deno", "bun"],
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        highlights: include_str!("../queries/typescript/highlights.scm"),
        injections: include_str!("../queries/typescript/injections.scm"),
        brackets: include_str!("../queries/typescript/brackets.scm"),
        injects: &[],
    },
    Language {
        id: LanguageId::Tsx,
        name: "tsx",
        display_name: "TSX",
        extensions: &["tsx"],
        file_names: &[],
        interpreters: &[],
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_typescript::LANGUAGE_TSX.into()),
        highlights: include_str!("../queries/tsx/highlights.scm"),
        injections: include_str!("../queries/tsx/injections.scm"),
        brackets: include_str!("../queries/typescript/brackets.scm"),
        injects: &[],
    },
    Language {
        id: LanguageId::Php,
        name: "php",
        display_name: "PHP",
        extensions: &["php", "phtml", "php8"],
        file_names: &[],
        interpreters: &["php"],
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_php::LANGUAGE_PHP.into()),
        highlights: include_str!("../queries/php/highlights.scm"),
        injections: include_str!("../queries/php/injections.scm"),
        brackets: BRACKETS_DEFAULT,
        injects: &["html"],
    },
    Language {
        id: LanguageId::Html,
        name: "html",
        display_name: "HTML",
        extensions: &["html", "htm", "xhtml"],
        file_names: &[],
        interpreters: &[],
        line_comment: None,
        block_comment: Some(("<!--", "-->")),
        grammar: Some(|| tree_sitter_html::LANGUAGE.into()),
        highlights: include_str!("../queries/html/highlights.scm"),
        injections: include_str!("../queries/html/injections.scm"),
        brackets: include_str!("../queries/html/brackets.scm"),
        injects: &[],
    },
    Language {
        id: LanguageId::Json,
        name: "json",
        display_name: "JSON",
        extensions: &["json", "jsonc", "json5"],
        file_names: &[".prettierrc", ".eslintrc", "composer.lock"],
        interpreters: &[],
        line_comment: Some("//"),
        block_comment: None,
        grammar: Some(|| tree_sitter_json::LANGUAGE.into()),
        highlights: include_str!("../queries/json/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/json/brackets.scm"),
        injects: &[],
    },
    Language {
        id: LanguageId::PlainText,
        name: "text",
        display_name: "Plain Text",
        extensions: &["txt", "text", "log"],
        file_names: &[],
        interpreters: &[],
        line_comment: None,
        block_comment: None,
        grammar: None,
        highlights: "",
        injections: "",
        brackets: "",
        injects: &[],
    },
];

impl LanguageId {
    pub fn language(self) -> &'static Language {
        // Tabel berisi setiap varian; dijaga test `every_id_has_entry`.
        LANGUAGES
            .iter()
            .find(|language| language.id == self)
            .unwrap_or(&LANGUAGES[LANGUAGES.len() - 1])
    }

    pub fn name(self) -> &'static str {
        self.language().name
    }
}

/// Semua bahasa terdaftar (termasuk plain text).
pub fn all() -> &'static [Language] {
    LANGUAGES
}

/// Cari bahasa berdasarkan nama registry atau alias umum di injection
/// (`js`, `ts`, `rs`, ...).
pub fn by_name(name: &str) -> Option<&'static Language> {
    let name = name.trim().to_ascii_lowercase();
    let canonical = match name.as_str() {
        "rs" => "rust",
        "ts" => "typescript",
        "htm" | "xhtml" => "html",
        other => other,
    };
    LANGUAGES.iter().find(|language| language.name == canonical)
}

/// Deteksi bahasa dari nama file dan ekstensi.
pub fn detect(path: &Path) -> LanguageId {
    detect_with_first_line(path, "")
}

/// Deteksi bahasa dari path, lalu shebang di baris pertama kalau path tidak
/// memberi jawaban.
pub fn detect_with_first_line(path: &Path, first_line: &str) -> LanguageId {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    let lower = file_name.to_ascii_lowercase();

    if let Some(language) = LANGUAGES
        .iter()
        .find(|language| language.file_names.iter().any(|name| *name == file_name))
    {
        return language.id;
    }

    // Ekstensi terpanjang menang supaya `x.blade.php` tidak jatuh ke PHP.
    let mut best: Option<(&Language, usize)> = None;
    for language in LANGUAGES {
        for ext in language.extensions {
            let matches = lower.len() > ext.len() + 1
                && lower.ends_with(ext)
                && lower.as_bytes()[lower.len() - ext.len() - 1] == b'.';
            if matches && best.is_none_or(|(_, len)| ext.len() > len) {
                best = Some((language, ext.len()));
            }
        }
    }
    if let Some((language, _)) = best {
        return language.id;
    }

    detect_shebang(first_line).unwrap_or(LanguageId::PlainText)
}

fn detect_shebang(first_line: &str) -> Option<LanguageId> {
    let rest = first_line.strip_prefix("#!")?;
    let mut words = rest.split_whitespace();
    let program = words.next()?;
    let program = program.rsplit('/').next().unwrap_or(program);
    let interpreter = if program == "env" {
        words.find(|word| !word.starts_with('-'))?
    } else {
        program
    };
    // `python3.12` → `python3` → `python`
    let interpreter = interpreter.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    LANGUAGES
        .iter()
        .find(|language| language.interpreters.contains(&interpreter))
        .map(|language| language.id)
}
