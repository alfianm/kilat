//! Highlighter editor berbasis kilat-syntax, dipasang ke `EditorState`
//! lewat seam `InputHighlighter` gpui-component.
//!
//! - File kecil (≤ [`SYNC_PARSE_MAX_BYTES`]): parse inkremental sinkron di
//!   setiap perubahan (< 2 ms).
//! - File besar: parse di background; saat file dibuka tanpa jeda, saat
//!   mengetik dengan debounce pendek. Selama menunggu, tree lama yang sudah
//!   di-`edit` tetap dipakai sehingga warna tidak berkedip.
//! - Warna = engine yang sama dengan golden test (`SyntaxSnapshot`).

use std::{cell::RefCell, ops::Range, rc::Rc, sync::Arc, time::Duration};

use gpui_kit::component::input::{
    FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter, InputHighlighterFactory, Rope,
};
use gpui_kit::*;
use kilat_syntax::{LanguageId, SyntaxSnapshot};

use crate::backend::Shared;

/// Dokumen sampai ukuran ini di-parse sinkron (± 2.000 baris kode).
pub const SYNC_PARSE_MAX_BYTES: usize = 64 * 1024;
/// Jeda parse background setelah ketikan (file besar).
const EDIT_DEBOUNCE: Duration = Duration::from_millis(30);

/// Factory untuk `EditorState::set_highlighter_factory`.
pub(crate) fn highlighter_factory(shared: Rc<Shared>) -> InputHighlighterFactory {
    Rc::new(move |name: &str| {
        let language = kilat_syntax::by_name(name).filter(|language| language.has_grammar())?;
        let mut highlighter = KilatHighlighter::new(language.id);
        highlighter.shared = shared.clone();
        Some(Box::new(highlighter) as Box<dyn InputHighlighter>)
    })
}

struct State {
    /// Teks terbaru (dipakai predikat query seperti `#match?`).
    source: Arc<String>,
    snapshot: Option<SyntaxSnapshot>,
    version: u64,
    task: Option<Task<()>>,
}

pub struct KilatHighlighter {
    language: LanguageId,
    state: Rc<RefCell<State>>,
    shared: Rc<Shared>,
}

impl KilatHighlighter {
    pub fn new(language: LanguageId) -> Self {
        Self {
            language,
            state: Rc::new(RefCell::new(State {
                source: Arc::new(String::new()),
                snapshot: None,
                version: 0,
                task: None,
            })),
            shared: Rc::default(),
        }
    }
}

/// Buang warna `runs` di dalam `places`. Keduanya terurut; `runs` tetap tanpa
/// celah.
fn uncolored(
    runs: Vec<(Range<usize>, HighlightStyle)>,
    places: &[Range<usize>],
) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut result = Vec::with_capacity(runs.len());
    let first = runs.first().map_or(0, |(run, _)| run.start);
    let mut places = places[places.partition_point(|range| range.end <= first)..]
        .iter()
        .peekable();
    for (run, style) in runs {
        let mut start = run.start;
        while start < run.end {
            while places.next_if(|range| range.end <= start).is_some() {}
            let (end, style) = match places.peek() {
                Some(range) if range.start <= start => {
                    let color = None;
                    (range.end, HighlightStyle { color, ..style })
                }
                Some(range) => (range.start, style),
                None => (run.end, style),
            };
            let end = end.min(run.end);
            result.push((start..end, style));
            start = end;
        }
    }
    result
}

fn to_tree_sitter_edit(edit: &InputEdit) -> kilat_syntax::InputEdit {
    kilat_syntax::InputEdit {
        start_byte: edit.start_byte,
        old_end_byte: edit.old_end_byte,
        new_end_byte: edit.new_end_byte,
        start_position: kilat_syntax::Point::new(
            edit.start_position.row,
            edit.start_position.column,
        ),
        old_end_position: kilat_syntax::Point::new(
            edit.old_end_position.row,
            edit.old_end_position.column,
        ),
        new_end_position: kilat_syntax::Point::new(
            edit.new_end_position.row,
            edit.new_end_position.column,
        ),
    }
}

impl KilatHighlighter {
    fn apply(
        &mut self,
        edits: &[InputEdit],
        text: &Rope,
        window: &mut Window,
        cx: &mut Context<gpui_kit::component::input::EditorState>,
    ) {
        // Highlighter yang baru dibuat menerima edit kosong: teksnya masih sama.
        let is_change =
            |edit: &&InputEdit| edit.start_byte < edit.old_end_byte.max(edit.new_end_byte);
        for edit in edits.iter().filter(is_change) {
            self.shared.text_changed(edit);
        }
        let language = self.language;
        let source = Arc::new(text.to_string());
        let initial = {
            let mut state = self.state.borrow_mut();
            state.version += 1;
            state.source = source.clone();
            if let Some(snapshot) = state.snapshot.as_mut() {
                for edit in edits {
                    snapshot.edit(&to_tree_sitter_edit(edit));
                }
            }
            state.snapshot.is_none()
        };

        if source.len() <= SYNC_PARSE_MAX_BYTES {
            let mut state = self.state.borrow_mut();
            state.task = None;
            match SyntaxSnapshot::parse(language, &source, state.snapshot.as_ref()) {
                Ok(snapshot) => state.snapshot = Some(snapshot),
                Err(err) => tracing::debug!("parse: {err}"),
            }
            return;
        }

        // Weak: highlighter yang dibuang (bahasa diganti, tab ditutup) harus
        // ikut membatalkan parse-nya; Rc di sini membuat siklus task ↔ state.
        let weak_state = Rc::downgrade(&self.state);
        let (version, previous) = {
            let state = self.state.borrow();
            (state.version, state.snapshot.clone())
        };
        let delay = if initial {
            Duration::ZERO
        } else {
            EDIT_DEBOUNCE
        };
        let task = cx.spawn_in(window, async move |entity, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
            }
            let started = std::time::Instant::now();
            let parsed = cx
                .background_executor()
                .spawn(async move { SyntaxSnapshot::parse(language, &source, previous.as_ref()) })
                .await;
            {
                let Some(state) = weak_state.upgrade() else {
                    return;
                };
                let mut state = state.borrow_mut();
                if state.version != version {
                    return;
                }
                match parsed {
                    Ok(snapshot) => state.snapshot = Some(snapshot),
                    Err(err) => {
                        tracing::debug!("parse: {err}");
                        return;
                    }
                }
            }
            tracing::debug!(
                parse_ms = started.elapsed().as_millis(),
                initial,
                "parse background"
            );
            let _ = entity.update(cx, |_, cx| cx.notify());
        });
        self.state.borrow_mut().task = Some(task);
    }

    /// Span untuk `range` dengan teks terbaru (untuk test dan styles).
    fn spans(&self, range: &Range<usize>) -> Vec<kilat_syntax::Span> {
        let state = self.state.borrow();
        match &state.snapshot {
            Some(snapshot) => snapshot.highlight_range(&state.source, range.clone()),
            None => Vec::new(),
        }
    }
}

impl InputHighlighter for KilatHighlighter {
    fn language(&self) -> SharedString {
        self.language.name().into()
    }

    fn update(
        &mut self,
        edit: Option<InputEdit>,
        text: &Rope,
        _folding: bool,
        window: &mut Window,
        cx: &mut Context<gpui_kit::component::input::EditorState>,
    ) {
        let edits: Vec<InputEdit> = edit.into_iter().collect();
        self.apply(&edits, text, window, cx);
    }

    fn update_batch(
        &mut self,
        edits: &[(InputEdit, Rope)],
        _folding: bool,
        window: &mut Window,
        cx: &mut Context<gpui_kit::component::input::EditorState>,
    ) {
        let Some((_, text)) = edits.last() else {
            return;
        };
        let only_edits: Vec<InputEdit> = edits.iter().map(|(edit, _)| *edit).collect();
        self.apply(&only_edits, text, window, cx);
    }

    fn styles(
        &self,
        range: &Range<usize>,
        resolver: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        // Runs harus menutup seluruh `range` tanpa celah.
        let mut runs = Vec::new();
        let mut cursor = range.start;
        for span in self.spans(range) {
            if span.range.start > cursor {
                runs.push((cursor..span.range.start, HighlightStyle::default()));
            }
            let style = resolver.style(&span.capture).unwrap_or_default();
            runs.push((span.range.clone(), style));
            cursor = span.range.end;
        }
        if cursor < range.end {
            runs.push((cursor..range.end, HighlightStyle::default()));
        }
        let runs = uncolored(runs, &self.shared.found.borrow());
        uncolored(runs, &self.shared.brackets_in(range))
    }

    fn fold_ranges(&self, _: &Rope) -> Vec<FoldRange> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui_kit::component::input::{HighlightStyleResolver, InputHighlighter as _};
    use gpui_kit::{HighlightStyle, Hsla};
    use kilat_syntax::{LanguageId, SyntaxSnapshot};

    use super::KilatHighlighter;

    struct Names;

    impl HighlightStyleResolver for Names {
        fn style(&self, name: &str) -> Option<HighlightStyle> {
            // Warna dummy: keyword merah, string hijau.
            let color = match name.split('.').next()? {
                "keyword" => gpui_kit::red(),
                "string" => gpui_kit::green(),
                _ => return None,
            };
            Some(HighlightStyle {
                color: Some(color),
                ..Default::default()
            })
        }
    }

    fn parsed(text: &str) -> KilatHighlighter {
        let highlighter = KilatHighlighter::new(LanguageId::Rust);
        {
            let mut state = highlighter.state.borrow_mut();
            state.source = Arc::new(text.to_string());
            state.snapshot = Some(SyntaxSnapshot::parse(LanguageId::Rust, text, None).unwrap());
        }
        highlighter
    }

    /// Hanya teks hasil pencarian yang kehilangan warnanya.
    #[test]
    #[allow(clippy::single_range_in_vec_init)]
    fn found_text_has_no_syntax_color() {
        let text = "fn main() { let s = \"x\"; }";
        let highlighter = parsed(text);
        // Warna per huruf; gagal kalau ada celah atau tumpang tindih.
        let colors = |found: &[std::ops::Range<usize>], range: std::ops::Range<usize>| {
            highlighter.shared.found.replace(found.to_vec());
            let mut colors: Vec<Option<Hsla>> = Vec::new();
            for (run, style) in highlighter.styles(&range, &Names) {
                assert_eq!(run.start, range.start + colors.len(), "{found:?}");
                colors.resize(run.end - range.start, style.color);
            }
            assert_eq!(colors.len(), range.len(), "{found:?}");
            colors
        };
        let plain = colors(&[], 0..text.len());
        assert!(plain.contains(&Some(gpui_kit::red())));
        for found in [
            vec![0..text.len()],
            vec![0..2],
            vec![1..13],
            vec![0..1, 1..2, 12..14, 20..23],
            vec![13..14, 21..22, 25..26],
        ] {
            let mut expected = plain.clone();
            for range in &found {
                expected[range.clone()].fill(None);
            }
            for range in [0..text.len(), 1..22, 13..text.len()] {
                let expected = &expected[range.clone()];
                assert_eq!(
                    colors(&found, range.clone()),
                    expected,
                    "{found:?} {range:?}"
                );
            }
        }
    }

    #[test]
    fn styles_cover_range_without_gaps() {
        let text = "fn main() { let s = \"x\"; }";
        let highlighter = parsed(text);
        let range = 0..text.len();
        let runs = highlighter.styles(&range, &Names);
        let mut cursor = 0;
        for (run, _) in &runs {
            assert_eq!(run.start, cursor, "celah di {runs:?}");
            cursor = run.end;
        }
        assert_eq!(cursor, text.len());
        let keyword = runs.iter().find(|(run, _)| run.start == 0).unwrap();
        assert_eq!(keyword.1.color, Some(gpui_kit::red()));
        let string = runs
            .iter()
            .find(|(run, _)| &text[run.clone()] == "\"x\"")
            .unwrap();
        assert_eq!(string.1.color, Some(gpui_kit::green()));
        highlighter.state.borrow_mut().snapshot = None;
        assert_eq!(highlighter.styles(&(0..4), &Names).len(), 1);
    }
}
