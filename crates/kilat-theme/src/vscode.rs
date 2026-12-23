//! Importer tema VS Code (`colors` + `tokenColors`) → [`Theme`] Kilat.
//!
//! Setiap scope Kilat punya daftar kandidat scope TextMate berurutan; untuk
//! tiap kandidat dipilih aturan `tokenColors` dengan selector awalan
//! terpanjang (`keyword` cocok untuk `keyword.control`). Selector bertingkat
//! (mengandung spasi) dilewati. Scope tanpa aturan jatuh ke foreground.

use std::collections::BTreeMap;

use kilat_syntax::Scope;
use serde_json::Value;

use crate::{Appearance, Rgba, Theme, ThemeError, UiColors};

/// Kandidat scope TextMate per scope Kilat, dari yang paling diutamakan.
const CANDIDATES: &[(Scope, &[&str])] = &[
    (
        Scope::Keyword,
        &[
            "keyword.control",
            "keyword",
            "storage.type",
            "storage.modifier",
        ],
    ),
    (
        Scope::Function,
        &[
            "entity.name.function",
            "support.function",
            "meta.function-call",
        ],
    ),
    (
        Scope::Type,
        &[
            "entity.name.type",
            "entity.name.class",
            "support.type",
            "support.class",
        ],
    ),
    (
        Scope::Variable,
        &["variable.other.readwrite", "variable.other", "variable"],
    ),
    (Scope::Parameter, &["variable.parameter"]),
    (
        Scope::Property,
        &[
            "variable.other.property",
            "variable.other.object.property",
            "support.type.property-name",
            "meta.object-literal.key",
        ],
    ),
    (Scope::String, &["string.quoted", "string"]),
    (
        Scope::Constant,
        &[
            "constant.numeric",
            "constant.language",
            "constant.other",
            "constant",
        ],
    ),
    (
        Scope::Comment,
        &["comment", "punctuation.definition.comment"],
    ),
    (Scope::Tag, &["entity.name.tag"]),
    (
        Scope::Punctuation,
        &["punctuation.separator", "punctuation", "meta.brace"],
    ),
    (Scope::Operator, &["keyword.operator"]),
];

/// Hapus komentar `//` dan `/* */` serta koma sebelum `}`/`]` (JSONC VS Code),
/// tanpa menyentuh isi string.
fn strip_jsonc(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if c == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match (c, chars.peek()) {
            ('"', _) => {
                in_string = true;
                out.push(c);
            }
            ('/', Some('/')) => {
                for next in chars.by_ref() {
                    if next == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            ('/', Some('*')) => {
                chars.next();
                let mut prev = '\0';
                for next in chars.by_ref() {
                    if prev == '*' && next == '/' {
                        break;
                    }
                    prev = next;
                }
            }
            _ => out.push(c),
        }
    }
    // Koma menggantung: `,` diikuti whitespace lalu `}` atau `]`.
    let mut cleaned = String::with_capacity(out.len());
    let bytes: Vec<char> = out.chars().collect();
    let mut in_string = false;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if in_string {
            cleaned.push(c);
            if c == '\\' && i + 1 < bytes.len() {
                cleaned.push(bytes[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            cleaned.push(c);
        } else if c == ',' {
            let next = bytes[i + 1..].iter().find(|c| !c.is_whitespace());
            if !matches!(next, Some('}') | Some(']')) {
                cleaned.push(c);
            }
        } else {
            cleaned.push(c);
        }
        i += 1;
    }
    cleaned
}

/// Satu aturan `tokenColors`: selector sederhana → warna foreground.
struct Rule {
    selector: String,
    color: Rgba,
}

fn rules(token_colors: Option<&Value>) -> Vec<Rule> {
    let mut rules = Vec::new();
    let Some(entries) = token_colors.and_then(Value::as_array) else {
        return rules;
    };
    for entry in entries {
        let Some(color) = entry
            .pointer("/settings/foreground")
            .and_then(Value::as_str)
            .and_then(|value| value.parse::<Rgba>().ok())
        else {
            continue;
        };
        let selectors: Vec<String> = match entry.get("scope") {
            Some(Value::String(scope)) => scope.split(',').map(str::to_string).collect(),
            Some(Value::Array(items)) => items
                .iter()
                .filter_map(Value::as_str)
                .flat_map(|scope| scope.split(','))
                .map(str::to_string)
                .collect(),
            _ => continue,
        };
        for selector in selectors {
            let selector = selector.trim();
            if selector.is_empty() || selector.contains(char::is_whitespace) {
                continue;
            }
            rules.push(Rule {
                selector: selector.to_string(),
                color,
            });
        }
    }
    rules
}

/// Warna aturan dengan selector awalan terpanjang yang cocok dengan
/// `candidate`. Saat panjang sama, aturan yang lebih akhir menang (seperti
/// VS Code).
fn best_match(rules: &[Rule], candidate: &str) -> Option<Rgba> {
    rules
        .iter()
        .filter(|rule| {
            candidate == rule.selector
                || candidate
                    .strip_prefix(rule.selector.as_str())
                    .is_some_and(|rest| rest.starts_with('.'))
        })
        .max_by_key(|rule| rule.selector.len())
        .map(|rule| rule.color)
}

fn color(colors: Option<&Value>, keys: &[&str]) -> Option<Rgba> {
    let colors = colors?;
    keys.iter()
        .find_map(|key| colors.get(*key)?.as_str()?.parse::<Rgba>().ok())
}

fn luminance(color: Rgba) -> f32 {
    (0.2126 * f32::from(color.r) + 0.7152 * f32::from(color.g) + 0.0722 * f32::from(color.b))
        / 255.0
}

/// Import tema VS Code (JSON atau JSONC).
pub fn import_vscode(source: &str, fallback_name: &str) -> Result<Theme, ThemeError> {
    let json: Value = serde_json::from_str(&strip_jsonc(source))
        .map_err(|err| ThemeError::Parse(format!("JSON tema VS Code: {err}")))?;
    let colors = json.get("colors");
    let rules = rules(json.get("tokenColors"));

    let background = color(colors, &["editor.background"]).unwrap_or(Rgba {
        r: 0x1E,
        g: 0x1E,
        b: 0x1E,
        a: 255,
    });
    let foreground = color(colors, &["editor.foreground", "foreground"]).unwrap_or(Rgba {
        r: 0xD4,
        g: 0xD4,
        b: 0xD4,
        a: 255,
    });
    let appearance = match json.get("type").and_then(Value::as_str) {
        Some("light") | Some("hc-light") => Appearance::Light,
        Some(_) => Appearance::Dark,
        None if luminance(background) > 0.5 => Appearance::Light,
        None => Appearance::Dark,
    };
    let pick = |keys: &[&str], fallback: Rgba| color(colors, keys).unwrap_or(fallback);

    let mut syntax = BTreeMap::new();
    for (scope, candidates) in CANDIDATES {
        if let Some(found) = candidates
            .iter()
            .find_map(|candidate| best_match(&rules, candidate))
        {
            syntax.insert(*scope, found);
        }
    }

    let brackets: Vec<Rgba> = ["1", "2", "3"]
        .iter()
        .filter_map(|n| color(colors, &[&format!("editorBracketHighlight.foreground{n}")]))
        .collect();
    let error = pick(&["errorForeground", "editorError.foreground"], foreground);
    // Bawaan VS Code. `foreground` membuat tulisan di atasnya tidak terlihat.
    let default_selection = match appearance {
        Appearance::Dark => Rgba {
            r: 0x26,
            g: 0x4F,
            b: 0x78,
            a: 255,
        },
        Appearance::Light => Rgba {
            r: 0xAD,
            g: 0xD6,
            b: 0xFF,
            a: 255,
        },
    };
    let selection = pick(&["editor.selectionBackground"], default_selection);
    let line_highlight = pick(&["editor.lineHighlightBackground"], background);
    let border = pick(
        &["editorGroup.border", "panel.border", "sideBar.border"],
        background,
    );
    let muted = pick(
        &["descriptionForeground", "editorLineNumber.foreground"],
        foreground,
    );
    // Sebagian tema menyembunyikan garis fokus dengan warna transparan penuh.
    let accent = color(colors, &["focusBorder"])
        .filter(|accent| accent.a > 0)
        .or_else(|| color(colors, &["textLink.foreground"]))
        .unwrap_or(foreground);

    Ok(Theme {
        name: json
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(fallback_name)
            .to_string(),
        appearance,
        colors: UiColors {
            background,
            foreground,
            selection,
            cursor: pick(&["editorCursor.foreground"], foreground),
            line_highlight,
            gutter: pick(&["editorLineNumber.foreground"], muted),
            gutter_active: pick(
                &["editorLineNumber.activeForeground", "editor.foreground"],
                foreground,
            ),
            sidebar: pick(&["sideBar.background", "editor.background"], background),
            border,
            muted,
            accent,
            strong: foreground,
            row_active: selection,
            row_hover: line_highlight,
            raised: selection,
            field_border: muted,
            match_background: selection,
            match_text: foreground,
            guide: border,
            error,
            warning: pick(
                &["editorWarning.foreground", "list.warningForeground"],
                foreground,
            ),
        },
        syntax,
        brackets,
        unmatched_bracket: pick(
            &["editorBracketHighlight.unexpectedBracket.foreground"],
            error,
        ),
    })
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use super::*;

    fn fixture(name: &str) -> String {
        fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/themes")
                .join(name),
        )
        .unwrap()
    }

    /// AC T16: One Dark Pro terimpor dengan warna yang dikenal.
    #[test]
    fn imports_one_dark_pro() {
        let theme = import_vscode(&fixture("one-dark-pro.json"), "x").unwrap();
        assert_eq!(theme.name, "One Dark Pro");
        assert_eq!(theme.appearance, Appearance::Dark);
        assert_eq!(theme.colors.background.to_string(), "#282C34");
        assert_eq!(theme.color(Scope::Keyword).to_string(), "#C678DD");
        assert_eq!(theme.color(Scope::String).to_string(), "#98C379");
        assert_eq!(theme.color(Scope::Function).to_string(), "#61AFEF");
        assert!(theme.syntax.len() >= 10, "{:?}", theme.syntax);
    }

    /// AC T16: GitHub Dark terimpor (tanpa field `type`).
    #[test]
    fn imports_github_dark() {
        let theme = import_vscode(&fixture("github-dark.json"), "x").unwrap();
        assert_eq!(theme.name, "GitHub Dark");
        assert_eq!(theme.appearance, Appearance::Dark);
        assert_eq!(theme.colors.background.to_string(), "#24292E");
        assert_eq!(theme.color(Scope::Keyword).to_string(), "#F97583");
        assert_eq!(theme.color(Scope::String).to_string(), "#9ECBFF");
        assert_eq!(theme.color(Scope::Comment).to_string(), "#6A737D");
    }

    /// AC T16: scope yang tidak terpetakan jatuh ke foreground tanpa panic.
    #[test]
    fn unmapped_scopes_fall_back_to_foreground() {
        let source = r##"{
            // komentar JSONC
            "name": "Minimal",
            "colors": { "editor.background": "#ffffff", "editor.foreground": "#111111", },
            "tokenColors": [
                { "scope": "keyword", "settings": { "foreground": "#ff0000" } },
                { "scope": "meta.something string", "settings": { "foreground": "#00ff00" } },
                { "scope": ["comment"], "settings": { "fontStyle": "italic" } },
                { "settings": { "foreground": "#123456" } },
                { "scope": "string", "settings": { "foreground": "bukan-warna" } },
            ],
        }"##;
        let theme = import_vscode(source, "x").unwrap();
        assert_eq!(
            theme.appearance,
            Appearance::Light,
            "dari luminansi background"
        );
        assert_eq!(theme.color(Scope::Keyword).to_string(), "#FF0000");
        assert_eq!(theme.color(Scope::String).to_string(), "#111111");
        assert_eq!(theme.color(Scope::Tag).to_string(), "#111111");
        assert!(theme.brackets.is_empty());
        assert_eq!(theme.bracket_color(2).to_string(), "#111111");
        assert!(import_vscode("bukan json", "x").is_err());
        assert!(import_vscode("{}", "kosong").unwrap().name == "kosong");
    }

    #[test]
    fn longest_prefix_wins() {
        let rules = vec![
            Rule {
                selector: "keyword".into(),
                color: "#111111".parse().unwrap(),
            },
            Rule {
                selector: "keyword.control".into(),
                color: "#222222".parse().unwrap(),
            },
            Rule {
                selector: "keywordx".into(),
                color: "#333333".parse().unwrap(),
            },
        ];
        assert_eq!(
            best_match(&rules, "keyword.control.flow").map(|c| c.to_string()),
            Some("#222222".into())
        );
        assert_eq!(
            best_match(&rules, "keyword.operator").map(|c| c.to_string()),
            Some("#111111".into())
        );
        assert_eq!(best_match(&rules, "key"), None);
    }

    #[test]
    fn jsonc_strip_keeps_strings() {
        let cleaned = strip_jsonc(r#"{"a": "http://x//y", /* b */ "c": [1, 2,], }"#);
        let value: Value = serde_json::from_str(&cleaned).unwrap();
        assert_eq!(value["a"], "http://x//y");
        assert_eq!(value["c"].as_array().unwrap().len(), 2);
    }
}
