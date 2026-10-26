//! Find/replace dalam teks: literal atau regex, case-sensitive atau tidak.

use std::ops::Range;

use regex::{Regex, RegexBuilder};

/// Batas hasil supaya pola yang terlalu umum di file besar tidak membekukan
/// UI; sisanya dilaporkan lewat [`Matches::truncated`].
pub const MAX_MATCHES: usize = 100_000;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchQuery {
    pub pattern: String,
    /// Pola diperlakukan sebagai regex (sintaks crate `regex`).
    pub regex: bool,
    pub case_sensitive: bool,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SearchError {
    #[error("regex tidak valid: {0}")]
    InvalidRegex(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Matches {
    /// Rentang byte, terurut, tidak tumpang tindih, tidak kosong.
    pub ranges: Vec<Range<usize>>,
    pub truncated: bool,
}

impl SearchQuery {
    pub fn literal(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            regex: false,
            case_sensitive: false,
        }
    }

    pub(crate) fn compile(&self) -> Result<Regex, SearchError> {
        let source = if self.regex {
            self.pattern.clone()
        } else {
            regex::escape(&self.pattern)
        };
        RegexBuilder::new(&source)
            .case_insensitive(!self.case_sensitive)
            .multi_line(true)
            .size_limit(1 << 22)
            .build()
            .map_err(|err| SearchError::InvalidRegex(err.to_string()))
    }
}

/// Semua kemunculan `query` di `text`. Pola kosong = tidak ada hasil.
/// Kecocokan kosong (mis. regex `^`) dilewati.
pub fn find_all(text: &str, query: &SearchQuery) -> Result<Matches, SearchError> {
    if query.pattern.is_empty() {
        return Ok(Matches::default());
    }
    let regex = query.compile()?;
    let mut matches = Matches::default();
    for found in regex.find_iter(text) {
        if found.is_empty() {
            continue;
        }
        if matches.ranges.len() == MAX_MATCHES {
            matches.truncated = true;
            break;
        }
        matches.ranges.push(found.range());
    }
    Ok(matches)
}

/// Teks pengganti untuk satu kecocokan di `range`. Mode regex mendukung
/// referensi grup (`$1`, `${nama}`); mode literal memakai `replacement`
/// apa adanya.
pub fn replacement_for(
    text: &str,
    range: Range<usize>,
    query: &SearchQuery,
    replacement: &str,
) -> Result<String, SearchError> {
    if !query.regex {
        return Ok(replacement.to_string());
    }
    let regex = query.compile()?;
    let Some(slice) = text.get(range.clone()) else {
        return Ok(replacement.to_string());
    };
    // Cocokkan ulang pada posisi aslinya supaya anchor (^, \b) tetap benar.
    let captures = regex
        .captures_at(text, range.start)
        .filter(|caps| caps.get(0).is_some_and(|m| m.range() == range));
    Ok(match captures {
        Some(caps) => {
            let mut out = String::new();
            caps.expand(replacement, &mut out);
            out
        }
        None => regex.replace(slice, replacement).into_owned(),
    })
}

/// Ganti semua kemunculan; kembalikan teks baru dan jumlah penggantian.
pub fn replace_all(
    text: &str,
    query: &SearchQuery,
    replacement: &str,
) -> Result<(String, usize), SearchError> {
    if query.pattern.is_empty() {
        return Ok((text.to_string(), 0));
    }
    let regex = query.compile()?;
    let mut count = 0;
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for caps in regex.captures_iter(text) {
        let Some(found) = caps.get(0) else {
            continue;
        };
        if found.is_empty() {
            continue;
        }
        out.push_str(&text[last..found.start()]);
        if query.regex {
            caps.expand(replacement, &mut out);
        } else {
            out.push_str(replacement);
        }
        last = found.end();
        count += 1;
    }
    out.push_str(&text[last..]);
    Ok((out, count))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(pattern: &str, regex: bool, case_sensitive: bool) -> SearchQuery {
        SearchQuery {
            pattern: pattern.into(),
            regex,
            case_sensitive,
        }
    }

    #[test]
    fn literal_case_insensitive_by_default() {
        let text = "Foo foo FOO f.o";
        let found = find_all(text, &SearchQuery::literal("foo")).unwrap();
        assert_eq!(found.ranges, vec![0..3, 4..7, 8..11]);
        // Literal: titik bukan wildcard.
        let found = find_all(text, &SearchQuery::literal("f.o")).unwrap();
        assert_eq!(found.ranges, vec![12..15]);
    }

    #[test]
    fn case_sensitive_toggle() {
        let found = find_all("Foo foo", &query("foo", false, true)).unwrap();
        assert_eq!(found.ranges, vec![4..7]);
    }

    #[test]
    fn regex_toggle() {
        let text = "let a1 = 1;\nlet b22 = 2;";
        let found = find_all(text, &query(r"[a-z]\d+", true, false)).unwrap();
        assert_eq!(found.ranges.len(), 2);
        let found = find_all(text, &query(r"^let", true, false)).unwrap();
        assert_eq!(found.ranges.len(), 2, "multi-line: ^ per baris");
        assert!(matches!(
            find_all(text, &query("(", true, false)),
            Err(SearchError::InvalidRegex(_))
        ));
        // Mode literal: "(" bukan error.
        assert!(
            find_all("f(x)", &query("(", false, false))
                .unwrap()
                .ranges
                .len()
                == 1
        );
    }

    #[test]
    fn empty_pattern_and_empty_matches() {
        assert_eq!(
            find_all("abc", &SearchQuery::default()).unwrap(),
            Matches::default()
        );
        let found = find_all("abc", &query("x*", true, false)).unwrap();
        assert!(found.ranges.is_empty(), "kecocokan kosong dilewati");
    }

    #[test]
    fn unicode_offsets_are_byte_ranges() {
        let text = "héllo héllo";
        let found = find_all(text, &SearchQuery::literal("héllo")).unwrap();
        assert_eq!(found.ranges, vec![0..6, 7..13]);
        assert_eq!(&text[found.ranges[1].clone()], "héllo");
    }

    #[test]
    fn replace_all_literal_and_regex_groups() {
        let (out, n) = replace_all("a.b a.b", &SearchQuery::literal("a.b"), "$1").unwrap();
        assert_eq!(
            (out.as_str(), n),
            ("$1 $1", 2),
            "literal: $1 tidak diekspansi"
        );

        let q = query(r"(\w+)@(\w+)", true, false);
        let (out, n) = replace_all("x@y dan p@q", &q, "$2@$1").unwrap();
        assert_eq!((out.as_str(), n), ("y@x dan q@p", 2));
    }

    #[test]
    fn replacement_for_single_match() {
        let text = "x@y dan p@q";
        let q = query(r"(\w+)@(\w+)", true, false);
        let found = find_all(text, &q).unwrap();
        let second = found.ranges[1].clone();
        assert_eq!(replacement_for(text, second, &q, "$2@$1").unwrap(), "q@p");
        assert_eq!(
            replacement_for(text, 0..3, &SearchQuery::literal("x@y"), "$9").unwrap(),
            "$9"
        );
    }

    #[test]
    fn matches_are_capped() {
        let text = "a".repeat(MAX_MATCHES + 10);
        let found = find_all(&text, &SearchQuery::literal("a")).unwrap();
        assert_eq!(found.ranges.len(), MAX_MATCHES);
        assert!(found.truncated);
    }
}
