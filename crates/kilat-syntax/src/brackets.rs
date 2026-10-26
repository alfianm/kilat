//! Bracket pair colorization: pasangan kurung dari `brackets.scm` (bukan
//! regex), sehingga kurung di dalam string/komentar tidak ikut, plus kurung
//! tanpa pasangan dari pemulihan error tree-sitter.

use std::ops::Range;

use streaming_iterator::StreamingIterator as _;
use tree_sitter::{Node, QueryCursor};

use crate::{LanguageId, SyntaxError, highlight::parse_layers};

/// Kurung yang diperiksa untuk "tanpa pasangan". `<`/`>` sengaja tidak
/// termasuk: di luar generic keduanya operator perbandingan.
const OPENERS: &[&str] = &["(", "[", "{"];
const CLOSERS: &[&str] = &[")", "]", "}"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BracketPair {
    pub open: Range<usize>,
    pub close: Range<usize>,
    /// Jumlah pasangan yang mengapit pasangan ini (0 = paling luar).
    pub depth: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Brackets {
    /// Terurut berdasarkan posisi kurung buka.
    pub pairs: Vec<BracketPair>,
    /// Kurung tanpa pasangan (diwarnai error + underline).
    pub unmatched: Vec<Range<usize>>,
}

impl Brackets {
    /// Pasangan terdalam yang kurungnya bersentuhan dengan `offset` (kursor
    /// tepat sebelum atau sesudah salah satu kurung), untuk highlight pasangan.
    pub fn pair_at(&self, offset: usize) -> Option<&BracketPair> {
        let touches = |range: &Range<usize>| range.start == offset || range.end == offset;
        self.pairs
            .iter()
            .filter(|pair| touches(&pair.open) || touches(&pair.close))
            .max_by_key(|pair| pair.depth)
    }
}

/// Hitung pasangan kurung `source` (termasuk lapisan injection).
pub fn brackets(id: LanguageId, source: &str) -> Result<Brackets, SyntaxError> {
    if !id.language().has_grammar() {
        return Ok(Brackets::default());
    }
    let mut pairs: Vec<(Range<usize>, Range<usize>)> = Vec::new();
    let mut unmatched: Vec<Range<usize>> = Vec::new();

    for layer in parse_layers(id, source)? {
        let Some(query) = &layer.config.brackets else {
            continue;
        };
        let (Some(open_ix), Some(close_ix)) = (
            query.capture_index_for_name("open"),
            query.capture_index_for_name("close"),
        ) else {
            continue;
        };
        let mut matched: Vec<Range<usize>> = Vec::new();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(query, layer.tree.root_node(), source.as_bytes());
        while let Some(m) = matches.next() {
            let node = |index| {
                m.captures
                    .iter()
                    .find(|capture| capture.index == index)
                    .map(|capture| capture.node)
            };
            let (Some(open), Some(close)) = (node(open_ix), node(close_ix)) else {
                continue;
            };
            match (open.is_missing(), close.is_missing()) {
                (false, false) => {
                    matched.push(open.byte_range());
                    matched.push(close.byte_range());
                    pairs.push((open.byte_range(), close.byte_range()));
                }
                (false, true) => unmatched.push(open.byte_range()),
                (true, false) => unmatched.push(close.byte_range()),
                (true, true) => {}
            }
        }
        collect_stray(layer.tree.root_node(), &matched, &mut unmatched);
    }

    pairs.sort_by_key(|(open, close)| (open.start, std::cmp::Reverse(close.end)));
    pairs.dedup();
    unmatched.sort_by_key(|range| range.start);
    unmatched.dedup();
    unmatched.retain(|range| {
        !pairs
            .iter()
            .any(|(open, close)| open == range || close == range)
    });

    // Kedalaman: jumlah pasangan terbuka yang mengapit kurung buka ini.
    let mut stack: Vec<usize> = Vec::new();
    let pairs = pairs
        .into_iter()
        .map(|(open, close)| {
            while stack.last().is_some_and(|&end| end <= open.start) {
                stack.pop();
            }
            let depth = stack.len();
            stack.push(close.end);
            BracketPair { open, close, depth }
        })
        .collect();

    Ok(Brackets { pairs, unmatched })
}

/// Kurung di dalam node ERROR yang tidak menjadi bagian pasangan mana pun.
fn collect_stray(root: Node, matched: &[Range<usize>], out: &mut Vec<Range<usize>>) {
    let mut cursor = root.walk();
    let mut in_error_depth: Vec<bool> = vec![root.is_error()];
    loop {
        let node = cursor.node();
        let inside_error = in_error_depth.last().copied().unwrap_or(false);
        if node.child_count() == 0 {
            let kind = node.kind();
            let is_bracket =
                !node.is_named() && (OPENERS.contains(&kind) || CLOSERS.contains(&kind));
            if is_bracket
                && inside_error
                && !node.is_missing()
                && !matched.contains(&node.byte_range())
            {
                out.push(node.byte_range());
            }
        }
        if cursor.goto_first_child() {
            let child_error = inside_error || cursor.node().is_error();
            in_error_depth.push(child_error);
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                in_error_depth.pop();
                let parent_error = in_error_depth.last().copied().unwrap_or(false);
                in_error_depth.push(parent_error || cursor.node().is_error());
                break;
            }
            if !cursor.goto_parent() {
                return;
            }
            in_error_depth.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text<'a>(source: &'a str, range: &Range<usize>) -> &'a str {
        &source[range.clone()]
    }

    #[test]
    fn nested_pairs_get_depths() {
        let source = "fn a() { let x = [1, (2)]; }";
        let result = brackets(LanguageId::Rust, source).unwrap();
        let summary: Vec<_> = result
            .pairs
            .iter()
            .map(|pair| {
                (
                    text(source, &pair.open),
                    text(source, &pair.close),
                    pair.depth,
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![("(", ")", 0), ("{", "}", 0), ("[", "]", 1), ("(", ")", 2)]
        );
        assert!(result.unmatched.is_empty());
    }

    #[test]
    fn brackets_in_strings_and_comments_are_ignored() {
        let source = "let s = \"(x) [y]\"; // {z}\nlet t = f(1);";
        let result = brackets(LanguageId::Rust, source).unwrap();
        assert_eq!(result.pairs.len(), 1, "{:?}", result.pairs);
        assert_eq!(text(source, &result.pairs[0].open), "(");
        assert!(result.pairs[0].open.start > source.find('\n').unwrap());
    }

    #[test]
    fn unmatched_brackets_are_reported() {
        let source = "fn a() { let x = (1 + 2; }";
        let result = brackets(LanguageId::Rust, source).unwrap();
        let opener = source.find("(1").unwrap();
        assert!(
            result.unmatched.iter().any(|range| range.start == opener),
            "{result:?}"
        );

        let source = "let x = [1, 2]];";
        let result = brackets(LanguageId::JavaScript, source).unwrap();
        let stray = source.rfind(']').unwrap();
        assert!(
            result.unmatched.iter().any(|range| range.start == stray),
            "{result:?}"
        );
        assert_eq!(result.pairs.len(), 1);
    }

    #[test]
    fn rust_generics_pair_angle_brackets() {
        let source = "let v: Vec<Option<u8>> = Vec::new(); if a < b {}";
        let result = brackets(LanguageId::Rust, source).unwrap();
        let angles: Vec<_> = result
            .pairs
            .iter()
            .filter(|pair| text(source, &pair.open) == "<")
            .map(|pair| pair.depth)
            .collect();
        assert_eq!(angles, vec![0, 1]);
        assert!(result.unmatched.is_empty(), "`a < b` bukan kurung");
    }

    #[test]
    fn injected_layers_contribute_pairs() {
        let source = "<div>\n<script>\nconst f = (a) => [a];\n</script>\n</div>\n";
        let result = brackets(LanguageId::Vue, source).unwrap();
        assert_eq!(result.pairs.len(), 2, "{result:?}");
    }

    #[test]
    fn pair_at_cursor() {
        let source = "f(g(1))";
        let result = brackets(LanguageId::JavaScript, source).unwrap();
        let inner = result.pair_at(3).unwrap();
        assert_eq!(inner.open, 3..4);
        assert_eq!(inner.close, 5..6);
        let outer = result.pair_at(7).unwrap();
        assert_eq!(outer.open, 1..2);
        assert!(result.pair_at(0).is_none());
    }

    #[test]
    fn plain_text_has_no_brackets() {
        assert_eq!(
            brackets(LanguageId::PlainText, "(((").unwrap(),
            Brackets::default()
        );
    }
}
