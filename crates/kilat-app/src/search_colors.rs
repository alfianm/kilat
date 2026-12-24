//! Warna sintaks untuk hasil "Cari di project", sama dengan di editor: dihitung
//! dari seluruh isi file, lalu dipotong untuk setiap baris hasil.

use std::{iter, ops::Range};

use gpui_kit::{
    HighlightStyle,
    component::{highlighter::HighlightTheme, input::HighlightStyleResolver as _},
};
use kilat_editor::{Decoration, load_file};
use kilat_search::FileMatches;
use kilat_syntax::{Span, SyntaxSnapshot, brackets};
use kilat_theme::Theme;

use crate::editor_pane::bracket_decorations;

/// Di baris yang lebih panjang (byte), editor hanya mewarnai kurungnya.
const MAX_TOKEN_LINE: usize = 10_000;

/// Potongan teks dan gayanya, terurut dan tidak tumpang tindih.
pub type Styles = Vec<(Range<usize>, HighlightStyle)>;

/// Gaya semua baris hasil di satu file. Potongannya bisa jutaan, jadi yang
/// disimpan hanya letaknya dan nomor gayanya di `styles`.
#[derive(Default)]
pub struct FileStyles {
    styles: Vec<HighlightStyle>,
    lines: Vec<Vec<(Range<u32>, u32)>>,
}

impl FileStyles {
    /// Gaya `LineMatch::text` di baris hasil `ix`; kosong kalau barisnya berubah
    /// sejak pencarian.
    pub fn line(&self, ix: usize) -> Styles {
        let pieces = self.lines.get(ix).into_iter().flatten();
        let styles = pieces.map(|(range, style)| {
            let range = range.start as usize..range.end as usize;
            (range, self.styles[*style as usize])
        });
        styles.collect()
    }

    fn push(&mut self, line: &[(Range<usize>, HighlightStyle)]) {
        let pieces = line.iter().map(|(range, style)| {
            let known = self.styles.iter().position(|known| known == style);
            let ix = known.unwrap_or_else(|| {
                self.styles.push(*style);
                self.styles.len() - 1
            });
            (range.start as u32..range.end as u32, ix as u32)
        });
        let pieces = pieces.collect();
        self.lines.push(pieces);
    }
}

/// Warnai semua baris di `found`. `None` kalau editor membuka filenya tanpa
/// warna.
pub fn file_styles(
    found: &FileMatches,
    max_highlight_bytes: u64,
    theme: &Theme,
    syntax: &HighlightTheme,
) -> Option<FileStyles> {
    let file = load_file(&found.path, max_highlight_bytes).ok()?;
    // Pencarian membaca file tanpa BOM.
    let text = file.text.strip_prefix('\u{feff}').unwrap_or(&file.text);
    let line_starts: Vec<_> = iter::once(0)
        .chain(text.match_indices('\n').map(|(ix, _)| ix + 1))
        .collect();
    let places = found.lines.iter().map(|line| {
        let start = *line_starts.get(line.line as usize)?;
        let now = text[start..].split('\n').next()?;
        let place = line.place_in(now)?;
        Some((start + place.start..start + place.end, now.len()))
    });
    let places: Vec<_> = places.collect();
    let known = || places.iter().flatten().map(|(place, _)| place);
    let shown = known().next()?.start..known().next_back()?.end;

    let snapshot = SyntaxSnapshot::parse(file.language, text, None).ok()?;
    let tokens = snapshot.highlight_range(text, shown);
    let brackets = brackets(file.language, text).unwrap_or_default();
    let mut brackets = bracket_decorations(&brackets, theme);
    brackets.sort_unstable_by_key(|bracket| bracket.range.start);

    let token_style = |token: &Span| syntax.style(&token.capture);
    let bracket_style = |bracket: &Decoration| Some(bracket.style());
    let mut styles = FileStyles::default();
    for place in &places {
        let Some((place, line_len)) = place else {
            styles.push(&[]);
            continue;
        };
        let brackets = cut(&brackets, |bracket| &bracket.range, bracket_style, place);
        if *line_len > MAX_TOKEN_LINE {
            styles.push(&brackets);
            continue;
        }
        let tokens = cut(&tokens, |token| &token.range, token_style, place);
        styles.push(&overlay(&tokens, &brackets));
    }
    Some(styles)
}

/// Gaya `items` di dalam `place`, dihitung dari awal `place`. `items` terurut
/// dan tidak tumpang tindih.
fn cut<T>(
    items: &[T],
    range: impl Fn(&T) -> &Range<usize>,
    style: impl Fn(&T) -> Option<HighlightStyle>,
    place: &Range<usize>,
) -> Styles {
    let first = items.partition_point(|item| range(item).end <= place.start);
    let inside = items[first..].iter();
    let inside = inside.take_while(|item| range(item).start < place.end);
    let cut = inside.filter_map(|item| {
        let start = range(item).start.max(place.start) - place.start;
        let end = range(item).end.min(place.end) - place.start;
        Some((start..end, style(item)?))
    });
    cut.collect()
}

/// `over` di atas `base`. Bukan `combine_highlights` milik GPUI: di sana tidak
/// tentu mana yang menang kalau keduanya mengatur warna.
pub fn overlay(
    base: &[(Range<usize>, HighlightStyle)],
    over: &[(Range<usize>, HighlightStyle)],
) -> Styles {
    let mut edges: Vec<_> = base
        .iter()
        .chain(over)
        .flat_map(|(range, _)| [range.start, range.end])
        .collect();
    edges.sort_unstable();
    edges.dedup();
    let at = |styles: &[(Range<usize>, HighlightStyle)], ix| {
        let (range, style) = styles.get(styles.partition_point(|(range, _)| range.end <= ix))?;
        range.contains(&ix).then_some(*style)
    };
    let pieces = edges.windows(2).filter_map(|edge| {
        let style = match (at(base, edge[0]), at(over, edge[0])) {
            (Some(base), Some(over)) => base.highlight(over),
            (base, over) => over.or(base)?,
        };
        Some((edge[0]..edge[1], style))
    });
    pieces.collect()
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::Path,
        sync::{Arc, Mutex, atomic::AtomicBool},
    };

    use gpui_kit::{
        AppContext as _, FontStyle, HighlightStyle, TestAppContext,
        component::{
            ActiveTheme as _,
            highlighter::HighlightTheme,
            input::{EditorState, InputHighlighter as _, Rope},
        },
    };
    use kilat_config::Settings;
    use kilat_editor::KilatHighlighter;
    use kilat_search::{FileMatches, ProjectSearchOptions, SearchQuery, search_project};
    use kilat_syntax::{Scope, brackets, detect, language};
    use kilat_theme::Theme;

    use super::{MAX_TOKEN_LINE, Styles, file_styles, overlay};
    use crate::{
        editor_pane::bracket_decorations,
        theme::{self, hsla},
    };

    fn start(cx: &mut TestAppContext) -> (Theme, Arc<HighlightTheme>) {
        let theme = theme::load(&Settings::default(), None);
        cx.update(|cx| {
            gpui_kit::init(cx);
            theme::apply(&theme, cx);
            (theme, cx.theme().highlight_theme.clone())
        })
    }

    /// Hasil pencarian regex `pattern` di `root`, urut nama file.
    fn find(root: &Path, pattern: &str) -> Vec<FileMatches> {
        let query = SearchQuery {
            pattern: pattern.into(),
            regex: true,
            case_sensitive: true,
        };
        let found = Mutex::new(Vec::new());
        let (options, cancel) = (ProjectSearchOptions::default(), AtomicBool::new(false));
        search_project(root, &query, options, &cancel, |file| {
            found.lock().unwrap().push(file)
        })
        .unwrap();
        let mut found = found.into_inner().unwrap();
        found.sort_by(|a, b| a.path.cmp(&b.path));
        found
    }

    /// Gaya setiap baris di `found`.
    fn line_styles(
        found: &FileMatches,
        limit: u64,
        theme: &Theme,
        syntax: &HighlightTheme,
    ) -> Option<Vec<Styles>> {
        let styles = file_styles(found, limit, theme, syntax)?;
        Some((0..found.lines.len()).map(|ix| styles.line(ix)).collect())
    }

    /// AC T26: di contoh semua bahasa, setiap huruf di setiap baris hasil
    /// bergaya sama dengan di editor. Kurungnya dibandingkan dengan warna yang
    /// diminta dari editor; yang digambarnya kadang warna token, karena
    /// `combine_highlights` tidak tentu memilih yang mana.
    #[gpui_kit::test]
    fn results_look_like_the_editor(cx: &mut TestAppContext) {
        let (theme, syntax) = start(cx);
        let vcx = cx.add_empty_window();
        let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
        let mut seen = Vec::new();
        for dir in fs::read_dir(samples).unwrap() {
            let dir = dir.unwrap().path();
            if dir.ends_with("sample-project") || dir.ends_with("themes") {
                continue;
            }
            // Setiap baris yang tidak kosong adalah hasil.
            for found in find(&dir, r"\S") {
                let language = detect(&found.path);
                let styles = line_styles(&found, u64::MAX, &theme, &syntax);
                if !language.language().has_grammar() {
                    assert_eq!(styles, None, "{}", found.path.display());
                    continue;
                }
                seen.push(language);
                let text = fs::read_to_string(&found.path).unwrap();
                let mut editor = vec![HighlightStyle::default(); text.len()];
                let tokens = vcx.update(|window, cx| {
                    let state = cx.new(|cx| EditorState::new(window, cx));
                    state.update(cx, |_, cx| {
                        let mut highlighter = KilatHighlighter::new(language);
                        highlighter.update(None, &Rope::from(&*text), false, window, cx);
                        highlighter.styles(&(0..text.len()), &*syntax)
                    })
                });
                for (range, style) in tokens {
                    editor[range].fill(style);
                }
                for bracket in bracket_decorations(&brackets(language, &text).unwrap(), &theme) {
                    for style in &mut editor[bracket.range.clone()] {
                        style.color = bracket.color;
                        style.underline = bracket.style().underline;
                    }
                }

                let lines: Vec<_> = text.split_inclusive('\n').collect();
                for (line, styles) in found.lines.iter().zip(styles.unwrap()) {
                    let ix = line.line as usize;
                    let indent = lines[ix].len() - lines[ix].trim_start().len();
                    let start = lines[..ix].concat().len() + indent;
                    let mut result = vec![HighlightStyle::default(); line.text.len()];
                    for (range, style) in styles {
                        result[range].fill(style);
                    }
                    let place = format!("{} baris {}", found.path.display(), ix + 1);
                    assert_eq!(line.text, text[start..start + line.text.len()], "{place}");
                    assert_eq!(result, editor[start..start + line.text.len()], "{place}");
                }
            }
        }
        for language in language::all().iter().filter(|it| !it.hidden) {
            assert!(
                !language.has_grammar() || seen.contains(&language.id),
                "tanpa contoh: {}",
                language.name
            );
        }
    }

    /// AC T26: warnanya mengikuti isi file yang sekarang. Baris yang berubah
    /// sejak pencarian, file besar, dan file tanpa bahasa tidak diwarnai.
    #[gpui_kit::test]
    fn changed_lines_and_plain_files_have_no_colors(cx: &mut TestAppContext) {
        let (theme, syntax) = start(cx);
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("a.rs");
        let text = "fn needle() {}\nfn needle_two() {}\nneedle();\n";
        fs::write(&path, text).unwrap();
        fs::write(tmp.path().join("b.txt"), text).unwrap();
        let [code, plain] = find(tmp.path(), "needle").try_into().unwrap();
        let styles = |found, limit| line_styles(found, limit, &theme, &syntax);

        let before = styles(&code, text.len() as u64).unwrap();
        assert!(before.len() == 3 && before.iter().all(|line| !line.is_empty()));
        assert_eq!(styles(&code, text.len() as u64 - 1), None);
        assert_eq!(styles(&plain, u64::MAX), None);

        // Baris kedua kini membuka komentar yang meliputi baris ketiga.
        fs::write(&path, text.replace("two() {}", "two() {} /*")).unwrap();
        let comment = Some(hsla(theme.color(Scope::Comment)));
        let after = styles(&code, u64::MAX).unwrap();
        assert_eq!(after[..2], [before[0].clone(), Styles::new()]);
        let [(range, style)] = &after[2][..] else {
            panic!("{:?}", after[2]);
        };
        assert_eq!((range.clone(), style.color), (0..9, comment));

        // Filenya memendek, lalu hilang.
        fs::write(&path, "fn needle() {}\n").unwrap();
        let after = styles(&code, u64::MAX).unwrap();
        assert_eq!(after, [before[0].clone(), Styles::new(), Styles::new()]);
        fs::remove_file(&path).unwrap();
        assert_eq!(styles(&code, u64::MAX), None);
    }

    /// AC T26: teks yang dimulai di tengah baris tetap berwarna sesuai
    /// letaknya, dan BOM atau CRLF tidak menggesernya.
    #[gpui_kit::test]
    fn colors_follow_the_place_of_the_text(cx: &mut TestAppContext) {
        let (theme, syntax) = start(cx);
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("a.rs");
        let styles = |text: &str| {
            fs::write(&path, text).unwrap();
            let found = find(tmp.path(), "needle").remove(0);
            let styles = line_styles(&found, u64::MAX, &theme, &syntax).unwrap();
            (found, styles)
        };
        let text = "fn needle() {}\n\t\tlet needle = \"a\";\n";
        let plain = styles(text).1;
        let windows = format!("\u{feff}{}", text.replace('\n', "\r\n"));
        assert_eq!(styles(&windows).1, plain);

        for (line_len, has_tokens) in [(MAX_TOKEN_LINE, true), (MAX_TOKEN_LINE + 1, false)] {
            let line = format!("let a = \"{}\"; needle(1); // ", "x".repeat(300));
            let (found, styles) = styles(&format!("{line:y<line_len$}\n"));
            let text = &found.lines[0].text;
            assert!(text.starts_with("xxx"));
            let shown = styles[0]
                .iter()
                .map(|(range, style)| (&text[range.clone()], style.color.unwrap()));
            let shown: Vec<_> = shown.filter(|(text, _)| text.len() < 100).collect();
            let color = |scope| hsla(theme.color(scope));
            let bracket = hsla(theme.bracket_color(0));
            if has_tokens {
                let first = &styles[0][0];
                assert_eq!(first.0, 0..text.find(';').unwrap());
                assert_eq!(first.1.color, Some(color(Scope::String)));
                assert_eq!(
                    shown,
                    [
                        (";", color(Scope::Punctuation)),
                        ("needle", color(Scope::Function)),
                        ("(", bracket),
                        ("1", color(Scope::Constant)),
                        (")", bracket),
                        (";", color(Scope::Punctuation)),
                    ]
                );
            } else {
                assert_eq!(shown, [("(", bracket), (")", bracket)]);
            }
        }

        // Kurung tanpa pasangan bergaris bawah.
        let styles = &styles("fn a() { needle] }").1[0];
        let error = Some(hsla(theme.unmatched_bracket));
        let (range, _) = styles
            .iter()
            .find(|(_, style)| style.color == error)
            .unwrap();
        assert_eq!(*range, 15..16);
        let underlined = styles.iter().filter(|(_, style)| style.underline.is_some());
        assert_eq!(
            underlined.map(|(range, _)| range).collect::<Vec<_>>(),
            [range]
        );
    }

    /// Yang di atas selalu menang, berapa pun potongannya; gaya lain di bawahnya
    /// tetap berlaku.
    #[test]
    fn the_top_style_always_wins() {
        let color = |color| HighlightStyle {
            color: Some(color),
            ..Default::default()
        };
        let base = HighlightStyle {
            font_style: Some(FontStyle::Italic),
            ..color(gpui_kit::red())
        };
        let over = color(gpui_kit::green());
        let bases: Styles = (0..500).map(|ix| (ix * 4..ix * 4 + 2, base)).collect();
        let overs: Styles = (0..500).map(|ix| (ix * 4 + 1..ix * 4 + 3, over)).collect();
        let both = HighlightStyle {
            font_style: Some(FontStyle::Italic),
            ..over
        };
        let expected: Styles = (0..500)
            .flat_map(|ix| {
                let start = ix * 4;
                [
                    (start..start + 1, base),
                    (start + 1..start + 2, both),
                    (start + 2..start + 3, over),
                ]
            })
            .collect();
        assert_eq!(overlay(&bases, &overs), expected);
        assert_eq!(overlay(&bases, &[]), bases);
        assert_eq!(overlay(&[], &overs), overs);
    }
}
