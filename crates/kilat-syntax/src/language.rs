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
    JavaScript,
    Css,
    Yaml,
    Toml,
    Markdown,
    Go,
    Python,
    Sql,
    Shell,
    Dockerfile,
    Vue,
    Blade,
    /// Bagian inline Markdown (hanya lewat injection).
    MarkdownInline,
    /// PHP tanpa tag `<?php` (hanya lewat injection Blade).
    PhpOnly,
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
    /// Hanya dipakai sebagai target injection; tidak pernah dideteksi dari file.
    pub hidden: bool,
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

/// Grammar Blade: tidak ada crate resmi, di-vendor sebagai git submodule
/// (`grammars/tree-sitter-blade`) dan di-compile oleh `build.rs`.
#[allow(unsafe_code)]
mod blade_grammar {
    use tree_sitter_language::LanguageFn;

    unsafe extern "C" {
        fn tree_sitter_blade() -> *const ();
    }

    // SAFETY: `tree_sitter_blade` dihasilkan `tree-sitter generate` dan
    // mengembalikan pointer `TSLanguage` statis yang valid selama program jalan.
    pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_blade) };
}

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
        hidden: false,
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
        hidden: false,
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
        hidden: false,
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
        hidden: false,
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
        injects: &["javascript", "css"],
        hidden: false,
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
        hidden: false,
    },
    Language {
        id: LanguageId::JavaScript,
        name: "javascript",
        display_name: "JavaScript",
        extensions: &["js", "mjs", "cjs", "jsx"],
        file_names: &[],
        interpreters: &["node"],
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_javascript::LANGUAGE.into()),
        highlights: include_str!("../queries/javascript/highlights.scm"),
        injections: include_str!("../queries/javascript/injections.scm"),
        brackets: include_str!("../queries/javascript/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Css,
        name: "css",
        display_name: "CSS",
        extensions: &["css"],
        file_names: &[],
        interpreters: &[],
        line_comment: None,
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_css::LANGUAGE.into()),
        highlights: include_str!("../queries/css/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/css/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Yaml,
        name: "yaml",
        display_name: "YAML",
        extensions: &["yaml", "yml"],
        file_names: &[],
        interpreters: &[],
        line_comment: Some("#"),
        block_comment: None,
        grammar: Some(|| tree_sitter_yaml::LANGUAGE.into()),
        highlights: include_str!("../queries/yaml/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/yaml/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Toml,
        name: "toml",
        display_name: "TOML",
        extensions: &["toml"],
        file_names: &["Cargo.lock", "Pipfile", "poetry.lock"],
        interpreters: &[],
        line_comment: Some("#"),
        block_comment: None,
        grammar: Some(|| tree_sitter_toml_ng::LANGUAGE.into()),
        highlights: include_str!("../queries/toml/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/toml/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Markdown,
        name: "markdown",
        display_name: "Markdown",
        extensions: &["md", "markdown", "mdown", "mkd"],
        file_names: &[],
        interpreters: &[],
        line_comment: None,
        block_comment: Some(("<!--", "-->")),
        grammar: Some(|| tree_sitter_md::LANGUAGE.into()),
        highlights: include_str!("../queries/markdown/highlights.scm"),
        injections: include_str!("../queries/markdown/injections.scm"),
        brackets: include_str!("../queries/markdown/brackets.scm"),
        injects: &["markdown_inline", "html", "yaml", "toml"],
        hidden: false,
    },
    Language {
        id: LanguageId::Go,
        name: "go",
        display_name: "Go",
        extensions: &["go"],
        file_names: &[],
        interpreters: &[],
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_go::LANGUAGE.into()),
        highlights: include_str!("../queries/go/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/go/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Python,
        name: "python",
        display_name: "Python",
        extensions: &["py", "pyi", "pyw"],
        file_names: &[],
        interpreters: &["python"],
        line_comment: Some("#"),
        block_comment: None,
        grammar: Some(|| tree_sitter_python::LANGUAGE.into()),
        highlights: include_str!("../queries/python/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/python/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Sql,
        name: "sql",
        display_name: "SQL",
        extensions: &["sql"],
        file_names: &[],
        interpreters: &[],
        line_comment: Some("--"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_sequel::LANGUAGE.into()),
        highlights: include_str!("../queries/sql/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/sql/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Shell,
        name: "bash",
        display_name: "Shell",
        extensions: &["sh", "bash", "zsh"],
        file_names: &[
            ".bashrc",
            ".bash_profile",
            ".zshrc",
            ".zprofile",
            ".profile",
            ".env",
        ],
        interpreters: &["sh", "bash", "zsh"],
        line_comment: Some("#"),
        block_comment: None,
        grammar: Some(|| tree_sitter_bash::LANGUAGE.into()),
        highlights: include_str!("../queries/bash/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/bash/brackets.scm"),
        injects: &[],
        hidden: false,
    },
    Language {
        id: LanguageId::Dockerfile,
        name: "dockerfile",
        display_name: "Dockerfile",
        extensions: &["dockerfile", "containerfile"],
        file_names: &["Dockerfile", "Containerfile"],
        interpreters: &[],
        line_comment: Some("#"),
        block_comment: None,
        grammar: Some(|| tree_sitter_containerfile::LANGUAGE.into()),
        highlights: include_str!("../queries/dockerfile/highlights.scm"),
        injections: include_str!("../queries/dockerfile/injections.scm"),
        brackets: include_str!("../queries/dockerfile/brackets.scm"),
        injects: &["bash"],
        hidden: false,
    },
    Language {
        id: LanguageId::Vue,
        name: "vue",
        display_name: "Vue",
        extensions: &["vue"],
        file_names: &[],
        interpreters: &[],
        line_comment: None,
        block_comment: Some(("<!--", "-->")),
        grammar: Some(|| tree_sitter_vue_next::LANGUAGE.into()),
        highlights: include_str!("../queries/vue/highlights.scm"),
        injections: include_str!("../queries/vue/injections.scm"),
        brackets: include_str!("../queries/vue/brackets.scm"),
        injects: &["javascript", "typescript", "css"],
        hidden: false,
    },
    Language {
        id: LanguageId::Blade,
        name: "blade",
        display_name: "Blade",
        extensions: &["blade.php"],
        file_names: &[],
        interpreters: &[],
        line_comment: None,
        block_comment: Some(("{{--", "--}}")),
        grammar: Some(|| blade_grammar::LANGUAGE.into()),
        highlights: include_str!("../queries/blade/highlights.scm"),
        injections: include_str!("../queries/blade/injections.scm"),
        brackets: include_str!("../queries/blade/brackets.scm"),
        injects: &["php_only", "javascript", "css"],
        hidden: false,
    },
    Language {
        id: LanguageId::MarkdownInline,
        name: "markdown_inline",
        display_name: "Markdown (inline)",
        extensions: &[],
        file_names: &[],
        interpreters: &[],
        line_comment: None,
        block_comment: None,
        grammar: Some(|| tree_sitter_md::INLINE_LANGUAGE.into()),
        highlights: include_str!("../queries/markdown_inline/highlights.scm"),
        injections: include_str!("../queries/markdown_inline/injections.scm"),
        brackets: include_str!("../queries/markdown_inline/brackets.scm"),
        injects: &["html"],
        hidden: true,
    },
    Language {
        id: LanguageId::PhpOnly,
        name: "php_only",
        display_name: "PHP",
        extensions: &[],
        file_names: &[],
        interpreters: &[],
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        grammar: Some(|| tree_sitter_php::LANGUAGE_PHP_ONLY.into()),
        highlights: include_str!("../queries/php_only/highlights.scm"),
        injections: "",
        brackets: include_str!("../queries/php_only/brackets.scm"),
        injects: &[],
        hidden: true,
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
        hidden: false,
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

/// Alias umum (atribut `lang`, info string code fence) → nama registry.
pub const ALIASES: &[(&str, &str)] = &[
    ("rs", "rust"),
    ("ts", "typescript"),
    ("mts", "typescript"),
    ("cts", "typescript"),
    ("js", "javascript"),
    ("jsx", "javascript"),
    ("mjs", "javascript"),
    ("cjs", "javascript"),
    ("node", "javascript"),
    ("htm", "html"),
    ("xhtml", "html"),
    ("py", "python"),
    ("python3", "python"),
    ("sh", "bash"),
    ("shell", "bash"),
    ("zsh", "bash"),
    ("shellscript", "bash"),
    ("console", "bash"),
    ("yml", "yaml"),
    ("md", "markdown"),
    ("golang", "go"),
    ("docker", "dockerfile"),
    ("containerfile", "dockerfile"),
    ("postgres", "sql"),
    ("postgresql", "sql"),
    ("mysql", "sql"),
    ("sqlite", "sql"),
    ("plsql", "sql"),
    ("jsonc", "json"),
    ("json5", "json"),
];

/// Cari bahasa berdasarkan nama registry atau alias (lihat [`ALIASES`]).
pub fn by_name(name: &str) -> Option<&'static Language> {
    let name = name.trim().to_ascii_lowercase();
    let canonical = ALIASES
        .iter()
        .find(|(alias, _)| *alias == name)
        .map_or(name.as_str(), |(_, target)| target);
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
    if lower.starts_with("dockerfile.") || lower.starts_with("containerfile.") {
        return LanguageId::Dockerfile;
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
