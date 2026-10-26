//! Operasi edit berbasis baris (fungsi murni atas teks + seleksi): toggle
//! komentar, duplikat baris, pindah baris, kata di kursor, kemunculan
//! berikutnya. Backend menerapkan hasilnya sebagai satu langkah undo.

use std::ops::Range;

/// Satu penggantian teks beserta seleksi sesudahnya (koordinat teks baru).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<usize>,
    pub text: String,
    pub selection: Range<usize>,
}

/// Rentang baris yang tercakup seleksi: dari awal baris `selection.start`
/// sampai akhir baris `selection.end` (tanpa newline). Seleksi yang berakhir
/// tepat di kolom 0 tidak mengikutkan baris itu.
pub fn line_block(text: &str, selection: &Range<usize>) -> Range<usize> {
    let start = text[..selection.start.min(text.len())]
        .rfind('\n')
        .map_or(0, |ix| ix + 1);
    let mut end_anchor = selection.end.min(text.len());
    if selection.end > selection.start && end_anchor > start && text[..end_anchor].ends_with('\n') {
        end_anchor -= 1;
    }
    let end = text[end_anchor..]
        .find('\n')
        .map_or(text.len(), |ix| end_anchor + ix);
    start..end.max(start)
}

/// Toggle komentar baris. Bahasa tanpa komentar baris memakai komentar blok
/// per baris (`<!-- ... -->`). `None` kalau bahasa tidak punya komentar.
pub fn toggle_line_comment(
    text: &str,
    selection: Range<usize>,
    line_comment: Option<&str>,
    block_comment: Option<(&str, &str)>,
) -> Option<TextEdit> {
    let block = line_block(text, &selection);
    let lines: Vec<&str> = text[block.clone()].split('\n').collect();
    let non_blank: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if non_blank.is_empty() {
        return None;
    }

    let new_lines: Vec<String> = if let Some(token) = line_comment {
        let commented = non_blank
            .iter()
            .all(|line| line.trim_start().starts_with(token));
        if commented {
            lines
                .iter()
                .map(|line| {
                    let indent = line.len() - line.trim_start().len();
                    let Some(rest) = line[indent..].strip_prefix(token) else {
                        return line.to_string();
                    };
                    let rest = rest.strip_prefix(' ').unwrap_or(rest);
                    format!("{}{rest}", &line[..indent])
                })
                .collect()
        } else {
            let indent = non_blank
                .iter()
                .map(|line| line.len() - line.trim_start().len())
                .min()
                .unwrap_or(0);
            lines
                .iter()
                .map(|line| {
                    if line.trim().is_empty() {
                        line.to_string()
                    } else {
                        format!("{}{token} {}", &line[..indent], &line[indent..])
                    }
                })
                .collect()
        }
    } else {
        let (open, close) = block_comment?;
        let commented = non_blank.iter().all(|line| {
            let trimmed = line.trim();
            trimmed.starts_with(open) && trimmed.ends_with(close)
        });
        lines
            .iter()
            .map(|line| {
                if line.trim().is_empty() {
                    return line.to_string();
                }
                let indent = &line[..line.len() - line.trim_start().len()];
                let content = line.trim();
                if commented {
                    let inner = &content[open.len()..content.len() - close.len()];
                    format!("{indent}{}", inner.trim())
                } else {
                    format!("{indent}{open} {content} {close}")
                }
            })
            .collect()
    };

    let replacement = new_lines.join("\n");
    let delta = replacement.len() as isize - (block.end - block.start) as isize;
    let selection = if selection.is_empty() {
        // Kursor bergeser sebanyak perubahan pada barisnya (baris pertama).
        let first_old = lines[0].len() as isize;
        let first_new = new_lines[0].len() as isize;
        let cursor = (selection.start as isize + (first_new - first_old)).max(block.start as isize);
        let cursor = (cursor as usize).min(block.start + replacement.len());
        cursor..cursor
    } else {
        block.start..(block.end as isize + delta) as usize
    };
    Some(TextEdit {
        range: block,
        text: replacement,
        selection,
    })
}

/// Duplikat baris yang tercakup seleksi ke bawah; seleksi ikut ke salinan.
pub fn duplicate_lines(text: &str, selection: Range<usize>) -> TextEdit {
    let block = line_block(text, &selection);
    let content = &text[block.clone()];
    let insert_at = block.end;
    let inserted = format!("\n{content}");
    let shift = inserted.len();
    TextEdit {
        range: insert_at..insert_at,
        text: inserted,
        selection: selection.start + shift..selection.end + shift,
    }
}

/// Pindahkan baris yang tercakup seleksi satu baris ke atas/bawah. `None`
/// kalau sudah di ujung dokumen.
pub fn move_lines(text: &str, selection: Range<usize>, up: bool) -> Option<TextEdit> {
    let block = line_block(text, &selection);
    let content = &text[block.clone()];
    if up {
        if block.start == 0 {
            return None;
        }
        let prev_start = text[..block.start - 1].rfind('\n').map_or(0, |ix| ix + 1);
        let prev = &text[prev_start..block.start - 1];
        let shift = prev.len() + 1;
        Some(TextEdit {
            range: prev_start..block.end,
            text: format!("{content}\n{prev}"),
            selection: selection.start - shift..selection.end - shift,
        })
    } else {
        if block.end >= text.len() {
            return None;
        }
        let next_end = text[block.end + 1..]
            .find('\n')
            .map_or(text.len(), |ix| block.end + 1 + ix);
        let next = &text[block.end + 1..next_end];
        let shift = next.len() + 1;
        Some(TextEdit {
            range: block.start..next_end,
            text: format!("{next}\n{content}"),
            selection: selection.start + shift..selection.end + shift,
        })
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// Rentang kata di `offset` (atau tepat sebelumnya).
pub fn word_at(text: &str, offset: usize) -> Option<Range<usize>> {
    let offset = offset.min(text.len());
    let start = text[..offset]
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_word_char(*c))
        .last()
        .map_or(offset, |(ix, _)| ix);
    let end = text[offset..]
        .char_indices()
        .take_while(|(_, c)| is_word_char(*c))
        .last()
        .map_or(offset, |(ix, c)| offset + ix + c.len_utf8());
    (start < end).then_some(start..end)
}

/// Kemunculan berikut `needle` setelah `after` (memutar ke awal), selain
/// rentang yang ada di `skip`.
pub fn next_occurrence(
    text: &str,
    needle: &str,
    after: usize,
    skip: &[Range<usize>],
) -> Option<Range<usize>> {
    if needle.is_empty() {
        return None;
    }
    let after = after.min(text.len());
    let candidates = text[after..]
        .match_indices(needle)
        .map(|(ix, _)| after + ix)
        .chain(text[..after].match_indices(needle).map(|(ix, _)| ix));
    candidates
        .map(|start| start..start + needle.len())
        .find(|range| !skip.contains(range))
}

#[cfg(test)]
// Daftar rentang satu elemen (`&[0..3]`) memang dimaksud sebagai daftar.
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    fn apply(text: &str, edit: &TextEdit) -> String {
        let mut out = text.to_string();
        out.replace_range(edit.range.clone(), &edit.text);
        out
    }

    #[test]
    fn line_block_covers_selected_lines() {
        let text = "aa\nbb\ncc\n";
        assert_eq!(line_block(text, &(4..4)), 3..5);
        assert_eq!(line_block(text, &(1..4)), 0..5);
        assert_eq!(
            line_block(text, &(0..6)),
            0..5,
            "berakhir di kolom 0: baris itu tidak ikut"
        );
        assert_eq!(line_block(text, &(9..9)), 9..9, "baris kosong terakhir");
    }

    #[test]
    fn toggle_comment_adds_and_removes() {
        let text = "fn a() {\n    let x = 1;\n\n    let y = 2;\n}\n";
        let sel = 9..text.find("2;").unwrap();
        let edit = toggle_line_comment(text, sel, Some("//"), None).unwrap();
        let commented = apply(text, &edit);
        assert_eq!(
            commented,
            "fn a() {\n    // let x = 1;\n\n    // let y = 2;\n}\n"
        );
        let edit = toggle_line_comment(&commented, edit.selection, Some("//"), None).unwrap();
        assert_eq!(apply(&commented, &edit), text);
    }

    #[test]
    fn toggle_comment_cursor_follows_line() {
        let text = "let x = 1;";
        let edit = toggle_line_comment(text, 4..4, Some("#"), None).unwrap();
        assert_eq!(apply(text, &edit), "# let x = 1;");
        assert_eq!(edit.selection, 6..6);
    }

    #[test]
    fn block_comment_fallback() {
        let text = "  <div>x</div>";
        let edit = toggle_line_comment(text, 3..3, None, Some(("<!--", "-->"))).unwrap();
        let commented = apply(text, &edit);
        assert_eq!(commented, "  <!-- <div>x</div> -->");
        let edit = toggle_line_comment(&commented, 3..3, None, Some(("<!--", "-->"))).unwrap();
        assert_eq!(apply(&commented, &edit), text);
        assert!(toggle_line_comment("x", 0..0, None, None).is_none());
    }

    #[test]
    fn duplicate_moves_selection_to_copy() {
        let text = "a\nbc\nd";
        let edit = duplicate_lines(text, 3..4);
        assert_eq!(apply(text, &edit), "a\nbc\nbc\nd");
        assert_eq!(edit.selection, 6..7);
        let edit = duplicate_lines(text, 5..6);
        assert_eq!(
            apply(text, &edit),
            "a\nbc\nd\nd",
            "baris terakhir tanpa newline"
        );
    }

    #[test]
    fn move_lines_up_and_down() {
        let text = "1\n2\n3";
        let up = move_lines(text, 2..2, true).unwrap();
        assert_eq!(apply(text, &up), "2\n1\n3");
        assert_eq!(up.selection, 0..0);
        let down = move_lines(text, 2..2, false).unwrap();
        assert_eq!(apply(text, &down), "1\n3\n2");
        assert_eq!(down.selection, 4..4);
        assert!(move_lines(text, 0..0, true).is_none());
        assert!(move_lines(text, 4..4, false).is_none());
        // Blok beberapa baris.
        let block = move_lines("a\nb\nc\nd", 2..5, false).unwrap();
        assert_eq!(apply("a\nb\nc\nd", &block), "a\nd\nb\nc");
    }

    #[test]
    fn word_and_occurrences() {
        let text = "foo bar foo $baz foo";
        assert_eq!(word_at(text, 1), Some(0..3));
        assert_eq!(word_at(text, 3), Some(0..3), "kursor tepat setelah kata");
        assert_eq!(word_at(text, 13), Some(12..16));
        assert_eq!(word_at("  ", 1), None);
        assert_eq!(next_occurrence(text, "foo", 3, &[0..3]), Some(8..11));
        assert_eq!(
            next_occurrence(text, "foo", 20, &[0..3, 8..11]),
            Some(17..20)
        );
        assert_eq!(
            next_occurrence(text, "foo", 11, &[0..3, 8..11, 17..20]),
            None
        );
        assert_eq!(
            next_occurrence(text, "foo", 18, &[17..20]),
            Some(0..3),
            "memutar ke awal"
        );
    }
}
