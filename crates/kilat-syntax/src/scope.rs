//! Pemetaan nama capture tree-sitter → scope tema Kilat (tabel di PRD).

/// Scope warna token di tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scope {
    Keyword,
    Function,
    Type,
    Variable,
    Parameter,
    Property,
    String,
    Constant,
    Comment,
    Tag,
    Punctuation,
    Operator,
}

impl Scope {
    pub const ALL: [Scope; 12] = [
        Scope::Keyword,
        Scope::Function,
        Scope::Type,
        Scope::Variable,
        Scope::Parameter,
        Scope::Property,
        Scope::String,
        Scope::Constant,
        Scope::Comment,
        Scope::Tag,
        Scope::Punctuation,
        Scope::Operator,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scope::Keyword => "keyword",
            Scope::Function => "function",
            Scope::Type => "type",
            Scope::Variable => "variable",
            Scope::Parameter => "parameter",
            Scope::Property => "property",
            Scope::String => "string",
            Scope::Constant => "constant",
            Scope::Comment => "comment",
            Scope::Tag => "tag",
            Scope::Punctuation => "punctuation",
            Scope::Operator => "operator",
        }
    }
}

/// Scope untuk nama capture (tanpa `@`). Nama mengikuti konvensi
/// nvim-treesitter dan query resmi; nama bertitik yang tidak dikenal jatuh ke
/// prefiksnya (`keyword.coroutine` → `keyword`). `None` = warna foreground.
pub fn scope_for_capture(capture: &str) -> Option<Scope> {
    match capture {
        "variable.parameter" | "parameter" => Some(Scope::Parameter),
        "variable.member" | "property" | "field" | "string.special.key" => Some(Scope::Property),
        "variable.builtin" => Some(Scope::Keyword),
        "constructor" => Some(Scope::Type),
        "tag.attribute" | "tag.delimiter" | "tag.error" => Some(Scope::Tag),
        "attribute" => Some(Scope::Constant),
        "escape" | "character" => Some(Scope::String),
        "number" | "float" | "boolean" | "number.float" => Some(Scope::Constant),
        // Nama lama nvim-treesitter.
        "conditional" | "repeat" | "include" | "exception" | "storageclass" | "type.qualifier"
        | "define" | "preproc" => Some(Scope::Keyword),
        "method" | "method.call" | "function.builtin" | "function.macro" => Some(Scope::Function),
        "namespace" | "module" => Some(Scope::Type),
        // At-rule CSS.
        "media" | "keyframes" | "import" | "charset" | "supports" => Some(Scope::Keyword),
        // Markdown (nama capture disesuaikan ke tema editor).
        "title" => Some(Scope::Tag),
        "link_uri" | "link_text" => Some(Scope::Function),
        "text.literal" => Some(Scope::String),
        "emphasis" => Some(Scope::Keyword),
        "emphasis.strong" => Some(Scope::Constant),
        "label" | "embedded" | "none" | "spell" | "nospell" | "conceal" => None,
        _ => prefix_scope(capture),
    }
}

fn prefix_scope(capture: &str) -> Option<Scope> {
    let head = capture.split('.').next().unwrap_or(capture);
    match head {
        "keyword" => Some(Scope::Keyword),
        "function" => Some(Scope::Function),
        "type" => Some(Scope::Type),
        "variable" => Some(Scope::Variable),
        "string" => Some(Scope::String),
        "constant" => Some(Scope::Constant),
        "comment" => Some(Scope::Comment),
        "tag" => Some(Scope::Tag),
        "punctuation" => Some(Scope::Punctuation),
        "operator" => Some(Scope::Operator),
        // Nama bertitik lain yang prefiksnya ada di tabel exact.
        _ if capture.contains('.') && head != capture => scope_for_capture(head),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prd_table_mapping() {
        let cases = [
            ("keyword", Scope::Keyword),
            ("keyword.function", Scope::Keyword),
            ("keyword.return", Scope::Keyword),
            ("function", Scope::Function),
            ("function.method", Scope::Function),
            ("function.call", Scope::Function),
            ("type", Scope::Type),
            ("type.builtin", Scope::Type),
            ("constructor", Scope::Type),
            ("variable", Scope::Variable),
            ("variable.parameter", Scope::Parameter),
            ("variable.member", Scope::Property),
            ("string", Scope::String),
            ("string.escape", Scope::String),
            ("string.special", Scope::String),
            ("number", Scope::Constant),
            ("boolean", Scope::Constant),
            ("constant", Scope::Constant),
            ("constant.builtin", Scope::Constant),
            ("comment", Scope::Comment),
            ("comment.documentation", Scope::Comment),
            ("tag", Scope::Tag),
            ("tag.attribute", Scope::Tag),
            ("tag.delimiter", Scope::Tag),
            ("punctuation.bracket", Scope::Punctuation),
            ("punctuation.delimiter", Scope::Punctuation),
            ("operator", Scope::Operator),
        ];
        for (capture, scope) in cases {
            assert_eq!(scope_for_capture(capture), Some(scope), "{capture}");
        }
    }

    #[test]
    fn markdown_and_css_captures() {
        assert_eq!(scope_for_capture("title"), Some(Scope::Tag));
        assert_eq!(scope_for_capture("link_uri"), Some(Scope::Function));
        assert_eq!(scope_for_capture("text.literal"), Some(Scope::String));
        assert_eq!(scope_for_capture("media"), Some(Scope::Keyword));
        assert_eq!(scope_for_capture("field"), Some(Scope::Property));
        assert_eq!(scope_for_capture("parameter"), Some(Scope::Parameter));
    }

    #[test]
    fn unknown_and_fallbacks() {
        assert_eq!(scope_for_capture("keyword.coroutine"), Some(Scope::Keyword));
        assert_eq!(scope_for_capture("number.float.hex"), Some(Scope::Constant));
        assert_eq!(scope_for_capture("embedded"), None);
        assert_eq!(scope_for_capture("label"), None);
        assert_eq!(scope_for_capture("totally.unknown"), None);
        assert_eq!(scope_for_capture(""), None);
    }

    #[test]
    fn names_are_unique() {
        let mut names: Vec<_> = Scope::ALL.iter().map(|s| s.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Scope::ALL.len());
    }
}
