//! Trait `EditorBackend` dan implementasinya di atas `EditorState`
//! gpui-component.

use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
};

use gpui_kit::base::input::{DiagnosticColors, InputEditorStyle};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{
    Editor, EditorState, InputEvent, Position, TabSize, TextDecoration, TextDecorationCollection,
};
use gpui_kit::*;
use kilat_syntax::LanguageId;

/// Posisi kursor 0-based: baris dan kolom (karakter UTF-16 seperti LSP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CursorPosition {
    pub line: u32,
    pub column: u32,
}

/// Lapisan dekorasi. Di dalam hasil pencarian hanya gaya hasil itu yang berlaku.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecorationLayer {
    /// Highlight pasangan kurung di posisi kursor (background).
    BracketMatch = 0,
    /// Warna kurung bergilir dan kurung tanpa pasangan.
    Brackets = 1,
    /// Hasil find in file, terurut.
    Search = 2,
}

/// Gaya untuk satu rentang byte; menimpa warna syntax highlight.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoration {
    pub range: Range<usize>,
    pub color: Option<Hsla>,
    pub background: Option<Hsla>,
    /// Garis bawah dengan warna ini.
    pub underline: Option<Hsla>,
}

impl Decoration {
    pub fn style(&self) -> HighlightStyle {
        HighlightStyle {
            color: self.color,
            background_color: self.background,
            underline: self.underline.map(|color| UnderlineStyle {
                thickness: px(1.),
                color: Some(color),
                wavy: false,
            }),
            ..Default::default()
        }
    }

    fn to_text_decoration(&self) -> TextDecoration {
        TextDecoration::new(self.range.clone(), self.style())
    }
}

/// Dekorasi satu lapisan selain [`DecorationLayer::Search`].
#[derive(Default)]
struct Layer {
    all: Vec<Decoration>,
    /// Ada yang sedang tertutup hasil pencarian.
    covered: bool,
}

/// Dipakai bersama [`CodeEditorBackend`] dan highlighter-nya.
///
/// Kalau beberapa gaya bertumpuk, pustaka tidak menentukan warna mana yang
/// menang. Padahal tulisan hasil pencarian harus terbaca di atas latarnya. Jadi
/// di dalam hasil pencarian, highlighter tidak memberi warna dan dekorasi
/// lapisan lain tidak dipasang.
#[derive(Default)]
pub(crate) struct Shared {
    /// Letak hasil pencarian yang tampil, terurut.
    pub(crate) found: RefCell<Vec<Range<usize>>>,
    layers: RefCell<[Layer; 2]>,
}

impl Shared {
    /// Letak dekorasi yang tersimpan tidak berlaku lagi. Yang sudah terpasang
    /// digeser pustaka sampai penggantinya selesai dihitung.
    pub(crate) fn text_changed(&self) {
        self.layers.take();
    }

    /// Dekorasi `layer` yang tidak tertutup hasil pencarian, atau `None` kalau
    /// yang terpasang masih sama. `replaced` kalau isi lapisannya baru.
    fn uncovered(&self, layer: usize, replaced: bool) -> Option<Vec<TextDecoration>> {
        let found = self.found.borrow();
        let is_covered = |decoration: &&Decoration| {
            let range = &decoration.range;
            let next = found.partition_point(|found| found.end <= range.start);
            found.get(next).is_some_and(|found| found.start < range.end)
        };
        let layer = &mut self.layers.borrow_mut()[layer];
        let covered = layer.all.iter().any(|decoration| is_covered(&decoration));
        let was_covered = std::mem::replace(&mut layer.covered, covered);
        (replaced || covered || was_covered).then(|| {
            let uncovered = layer
                .all
                .iter()
                .filter(|decoration| !is_covered(decoration));
            uncovered.map(Decoration::to_text_decoration).collect()
        })
    }
}

/// Opsi editor dari `settings.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorOptions {
    pub tab_size: usize,
    pub insert_spaces: bool,
    pub soft_wrap: bool,
    pub line_numbers: bool,
}

impl Default for EditorOptions {
    fn default() -> Self {
        Self {
            tab_size: 4,
            insert_spaces: true,
            soft_wrap: false,
            line_numbers: true,
        }
    }
}

/// Dipanggil dengan `true` saat editor mendapat fokus, `false` saat kehilangan.
pub type FocusCallback = Box<dyn Fn(bool, &mut App)>;

/// Operasi editor yang dipakai bagian lain Kilat. Semua method mengambil
/// `&self`: implementasi memegang handle entity yang murah di-clone.
pub trait EditorBackend: 'static {
    /// Ganti seluruh isi (tanpa riwayat undo) dan bahasa highlight.
    fn set_text(&self, text: &str, language: LanguageId, window: &mut Window, cx: &mut App);
    fn text(&self, cx: &App) -> String;
    fn set_language(&self, language: LanguageId, cx: &mut App);
    fn set_read_only(&self, read_only: bool, cx: &mut App);
    fn is_read_only(&self, cx: &App) -> bool;
    fn cursor(&self, cx: &App) -> CursorPosition;
    fn set_cursor(&self, position: CursorPosition, window: &mut Window, cx: &mut App);
    /// Baris pertama yang terlihat (setelah layout pertama).
    fn first_visible_line(&self, cx: &App) -> Option<usize>;
    /// Gulir supaya `line` (0-based) berada di atas viewport.
    fn scroll_to_line(&self, line: usize, cx: &mut App);
    fn set_soft_wrap(&self, soft_wrap: bool, window: &mut Window, cx: &mut App);
    fn focus(&self, window: &mut Window, cx: &mut App);
    /// Elemen yang dirender di area editor.
    fn element(&self, font_family: SharedString, font_size: Pixels, cx: &App) -> AnyElement;
    /// Langganan perubahan isi oleh user (bukan oleh `set_text`).
    fn on_change(&self, callback: Box<dyn Fn(&mut App)>, cx: &mut App) -> Subscription;
    /// Offset byte kursor aktif.
    fn cursor_offset(&self, cx: &App) -> usize;
    /// Langganan setiap kali state editor berubah (termasuk kursor pindah).
    fn on_state_change(&self, callback: Box<dyn Fn(&mut App)>, cx: &mut App) -> Subscription;
    /// Langganan saat editor mendapat atau kehilangan fokus. Window yang tidak
    /// aktif tetap menyimpan fokusnya.
    fn on_focus_change(
        &self,
        callback: FocusCallback,
        window: &mut Window,
        cx: &mut App,
    ) -> Subscription;
    /// Ganti seluruh dekorasi pada `layer`.
    fn set_decorations(&self, layer: DecorationLayer, decorations: &[Decoration], cx: &mut App);
    /// Pilih rentang byte dan gulir supaya terlihat.
    fn select_range(&self, range: Range<usize>, window: &mut Window, cx: &mut App);
    /// Rentang byte seleksi aktif.
    fn selection(&self, cx: &App) -> Range<usize>;
    /// Ganti rentang byte dengan `text` (satu langkah undo).
    fn replace_range(&self, range: Range<usize>, text: &str, window: &mut Window, cx: &mut App);
    /// Ganti seluruh isi sebagai satu langkah undo (beda dengan `set_text`).
    fn replace_all_text(&self, text: &str, window: &mut Window, cx: &mut App);
    /// Tambah seleksi/kursor baru (multi-cursor) tanpa membuang yang lama;
    /// seleksi baru menjadi seleksi aktif.
    fn add_selection(&self, range: Range<usize>, cx: &mut App);
    /// Terapkan hasil operasi baris sebagai satu langkah undo.
    fn apply_edit(&self, edit: &crate::ops::TextEdit, window: &mut Window, cx: &mut App) {
        self.replace_range(edit.range.clone(), &edit.text, window, cx);
        self.select_range(edit.selection.clone(), window, cx);
    }
}

/// Gaya bawaan `Editor`, kecuali warna nomor baris. gpui-component selalu
/// memakai `muted_foreground` dan `foreground` tema untuk nomor baris dan
/// mengabaikan `editor.line_number`. Di editor Kilat kedua field ini tidak
/// dipakai untuk hal lain: warna dasar kode berasal dari gaya teks elemen.
fn editor_style(cx: &App) -> InputEditorStyle {
    let theme = cx.theme();
    let style = &theme.highlight_theme.style;
    InputEditorStyle {
        foreground: style.editor_active_line_number.unwrap_or(theme.foreground),
        muted_foreground: style.editor_line_number.unwrap_or(theme.muted_foreground),
        background: style.editor_background.unwrap_or(theme.background),
        border: theme.border,
        selection: theme.selection,
        caret: theme.caret,
        diagnostics: DiagnosticColors {
            error: style.status.error(cx),
            warning: style.status.warning(cx),
            info: style.status.info(cx),
            hint: style.status.hint(cx),
        },
        highlight_styles: theme.highlight_theme.clone(),
        editor_invisible: style.editor_invisible,
        editor_active_line: style.editor_active_line,
        editor_gutter_background: style.editor_gutter_background,
        // Folding dimatikan di `CodeEditorBackend::new`.
        fold_icon_renderer: None,
    }
}

/// Backend v1: `EditorState` + `Editor` dari gpui-component.
#[derive(Clone)]
pub struct CodeEditorBackend {
    state: Entity<EditorState>,
    read_only: Rc<Cell<bool>>,
    /// Satu collection per [`DecorationLayer`], dibuat berurutan di awal
    /// supaya urutan prioritasnya tetap.
    decorations: Rc<[TextDecorationCollection; 3]>,
    shared: Rc<Shared>,
}

impl CodeEditorBackend {
    pub fn new(options: &EditorOptions, window: &mut Window, cx: &mut App) -> Self {
        crate::register_languages();
        let options = options.clone();
        let shared = Rc::<Shared>::default();
        let state = cx.new(|cx| {
            EditorState::new(window, cx)
                .language(LanguageId::PlainText.name())
                .line_number(options.line_numbers)
                .indent_guides(true)
                .tab_size(TabSize {
                    tab_size: options.tab_size,
                    hard_tabs: !options.insert_spaces,
                })
                .soft_wrap(options.soft_wrap)
                .folding(false)
        });
        state.update(cx, |state, cx| {
            // Highlight memakai engine kilat-syntax (lihat `highlighter.rs`).
            let factory = crate::highlighter::highlighter_factory(shared.clone());
            state.set_highlighter_factory(factory, cx);
        });
        let decorations = state.update(cx, |state, cx| {
            [
                state.create_decorations_collection(Vec::new(), cx),
                state.create_decorations_collection(Vec::new(), cx),
                state.create_decorations_collection(Vec::new(), cx),
            ]
        });
        Self {
            state,
            read_only: Rc::new(Cell::new(false)),
            decorations: Rc::new(decorations),
            shared,
        }
    }

    /// Entity mentah, hanya untuk test dan integrasi khusus backend.
    pub fn state(&self) -> &Entity<EditorState> {
        &self.state
    }

    /// Pasang dekorasi `layer` yang tidak tertutup hasil pencarian.
    fn show_uncovered(&self, layer: DecorationLayer, replaced: bool, cx: &mut App) {
        if let Some(uncovered) = self.shared.uncovered(layer as usize, replaced) {
            self.decorations[layer as usize].set(uncovered, cx);
        }
    }
}

impl EditorBackend for CodeEditorBackend {
    fn set_text(&self, text: &str, language: LanguageId, window: &mut Window, cx: &mut App) {
        let text = SharedString::from(text.to_string());
        self.state.update(cx, |state, cx| {
            state.set_highlighter(language.name(), cx);
            state.set_value(text, window, cx);
        });
    }

    fn text(&self, cx: &App) -> String {
        self.state.read(cx).text().to_string()
    }

    fn set_language(&self, language: LanguageId, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.set_highlighter(language.name(), cx));
    }

    fn set_read_only(&self, read_only: bool, cx: &mut App) {
        self.read_only.set(read_only);
        self.state
            .update(cx, |state, cx| state.set_readonly(read_only, cx));
    }

    fn is_read_only(&self, _: &App) -> bool {
        self.read_only.get()
    }

    fn cursor(&self, cx: &App) -> CursorPosition {
        let position = self.state.read(cx).cursor_position();
        CursorPosition {
            line: position.line,
            column: position.character,
        }
    }

    fn set_cursor(&self, position: CursorPosition, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.set_cursor_position(Position::new(position.line, position.column), window, cx);
        });
    }

    fn first_visible_line(&self, cx: &App) -> Option<usize> {
        self.state
            .read(cx)
            .visible_row_range()
            .map(|range| range.start)
    }

    fn scroll_to_line(&self, line: usize, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            let line_height = state.line_height().unwrap_or(px(20.));
            let mut offset = state.scroll_offset();
            offset.y = -(line_height * line as f32);
            state.set_scroll_offset(offset, cx);
        });
    }

    fn set_soft_wrap(&self, soft_wrap: bool, window: &mut Window, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.set_soft_wrap(soft_wrap, window, cx));
    }

    fn focus(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| state.focus(window, cx));
    }

    fn element(&self, font_family: SharedString, font_size: Pixels, cx: &App) -> AnyElement {
        let editor = Editor::new(&self.state)
            .readonly(self.is_read_only(cx))
            .bordered(false)
            .appearance(false)
            .p_0()
            .h(relative(1.))
            .font_family(font_family)
            .text_size(font_size);
        // `Editor` memasang gayanya sendiri setiap render. `prepaint` anak
        // pertama ini berjalan sesudah itu dan sebelum editor digambar.
        let Self {
            state,
            decorations,
            shared,
            ..
        } = self.clone();
        let restyle = canvas(
            move |_, _, cx| {
                let style = editor_style(cx);
                state.update(cx, |state, _| state.set_editor_style(style));
                // Hasil pencarian ikut bergeser saat teksnya diubah.
                let found = decorations[DecorationLayer::Search as usize].get_ranges(cx);
                shared.found.replace(found);
            },
            |_, _, _, _| {},
        );
        div()
            .size_full()
            .child(restyle.absolute())
            .child(editor)
            .into_any_element()
    }

    fn on_change(&self, callback: Box<dyn Fn(&mut App)>, cx: &mut App) -> Subscription {
        cx.subscribe(&self.state, move |_, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                callback(cx);
            }
        })
    }

    fn cursor_offset(&self, cx: &App) -> usize {
        self.state.read(cx).cursor()
    }

    fn on_state_change(&self, callback: Box<dyn Fn(&mut App)>, cx: &mut App) -> Subscription {
        cx.observe(&self.state, move |_, cx| callback(cx))
    }

    fn on_focus_change(
        &self,
        callback: FocusCallback,
        window: &mut Window,
        cx: &mut App,
    ) -> Subscription {
        window.subscribe(&self.state, cx, move |state, event, window, cx| {
            if matches!(event, InputEvent::Focus | InputEvent::Blur) {
                callback(state.focus_handle(cx).is_focused(window), cx);
            }
        })
    }

    fn set_decorations(&self, layer: DecorationLayer, decorations: &[Decoration], cx: &mut App) {
        if layer != DecorationLayer::Search {
            self.shared.layers.borrow_mut()[layer as usize].all = decorations.to_vec();
            self.show_uncovered(layer, true, cx);
            return;
        }
        let shown = decorations.iter().map(Decoration::to_text_decoration);
        self.decorations[layer as usize].set(shown.collect(), cx);
        let ranges = decorations
            .iter()
            .map(|decoration| decoration.range.clone());
        let found: Vec<_> = ranges.collect();
        if *self.shared.found.borrow() != found {
            self.shared.found.replace(found);
            self.show_uncovered(DecorationLayer::BracketMatch, false, cx);
            self.show_uncovered(DecorationLayer::Brackets, false, cx);
        }
    }

    fn select_range(&self, range: Range<usize>, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.set_selected_range(range, cx);
            state.focus(window, cx);
        });
    }

    fn selection(&self, cx: &App) -> Range<usize> {
        self.state.read(cx).selected_range()
    }

    fn replace_range(&self, range: Range<usize>, text: &str, window: &mut Window, cx: &mut App) {
        let text = SharedString::from(text.to_string());
        self.state.update(cx, |state, cx| {
            state.set_selected_range(range, cx);
            state.replace(text, window, cx);
        });
    }

    fn replace_all_text(&self, text: &str, window: &mut Window, cx: &mut App) {
        let text = SharedString::from(text.to_string());
        self.state
            .update(cx, |state, cx| state.replace_all(text, window, cx));
    }

    fn add_selection(&self, range: Range<usize>, cx: &mut App) {
        self.state
            .update(cx, |state, cx| state.add_selection(range, cx));
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use gpui_kit::component::input::HighlightStyleResolver;
    use gpui_kit::{
        Context, HighlightStyle, Hsla, IntoElement, Render, TestAppContext, VisualTestContext,
        Window, black, blue, combine_highlights, green, px, red, white,
    };
    use kilat_syntax::LanguageId;

    use super::{
        CodeEditorBackend, Decoration, DecorationLayer, EditorBackend as _, EditorOptions,
    };
    use crate::highlighter::highlighter_factory;

    const TEXT: &str = "if (a) { b(c); }\n";

    struct Host(CodeEditorBackend);

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.element("Menlo".into(), px(13.), cx)
        }
    }

    fn open<'a>(
        cx: &'a mut TestAppContext,
        text: &str,
    ) -> (CodeEditorBackend, &'a mut VisualTestContext) {
        cx.update(gpui_kit::init);
        let (host, vcx) = cx.add_window_view(|window, cx| {
            Host(CodeEditorBackend::new(
                &EditorOptions::default(),
                window,
                cx,
            ))
        });
        let backend = host.read_with(vcx, |host, _| host.0.clone());
        vcx.update(|window, cx| backend.set_text(text, LanguageId::Rust, window, cx));
        vcx.run_until_parked();
        (backend, vcx)
    }

    fn decoration(range: Range<usize>, color: Hsla, background: Option<Hsla>) -> Decoration {
        Decoration {
            range,
            color: Some(color),
            background,
            underline: None,
        }
    }

    /// Letak `pattern` di `text`.
    fn places(text: &str, pattern: &str) -> Vec<Range<usize>> {
        let starts = text.match_indices(pattern).map(|(start, _)| start);
        starts.map(|start| start..start + pattern.len()).collect()
    }

    fn brackets(text: &str) -> Vec<Decoration> {
        let found = text.match_indices(['(', ')', '{', '}']);
        found
            .map(|(start, _)| decoration(start..start + 1, green(), None))
            .collect()
    }

    fn shown(
        backend: &CodeEditorBackend,
        layer: DecorationLayer,
        vcx: &mut VisualTestContext,
    ) -> Vec<Range<usize>> {
        vcx.update(|_, cx| backend.decorations[layer as usize].get_ranges(cx))
    }

    struct Blue;

    impl HighlightStyleResolver for Blue {
        fn style(&self, _: &str) -> Option<HighlightStyle> {
            Some(blue().into())
        }
    }

    /// Setiap huruf hasil pencarian memakai warna hasil itu, meskipun di sana
    /// juga ada warna sintaks, warna kurung, dan latar pasangan kurung. Gayanya
    /// digabungkan dengan fungsi dan urutan yang sama dengan pustaka.
    #[gpui_kit::test]
    fn found_text_keeps_its_own_colors(cx: &mut TestAppContext) {
        let text = TEXT.repeat(100);
        let (backend, vcx) = open(cx, &text);
        let highlighter = vcx.update(|window, cx| {
            let mut highlighter = highlighter_factory(backend.shared.clone())("rust").unwrap();
            backend.state.update(cx, |state, cx| {
                highlighter.update(None, &state.text().clone(), false, window, cx);
            });
            highlighter
        });
        let mut found: Vec<_> = places(&text, "if (a")
            .into_iter()
            .chain(places(&text, "(c);"))
            .map(|range| decoration(range, white(), Some(black())))
            .collect();
        found.sort_by_key(|decoration| decoration.range.start);
        let pairs: Vec<_> = places(&text, "(")
            .into_iter()
            .map(|range| Decoration {
                color: None,
                ..decoration(range, white(), Some(red()))
            })
            .collect();
        vcx.update(|_, cx| {
            backend.set_decorations(DecorationLayer::Search, &found, cx);
            backend.set_decorations(DecorationLayer::Brackets, &brackets(&text), cx);
            backend.set_decorations(DecorationLayer::BracketMatch, &pairs, cx);
        });

        let mut styles = highlighter.styles(&(0..text.len()), &Blue);
        let search = found.iter().map(Decoration::to_text_decoration).collect();
        let brackets = backend
            .shared
            .uncovered(DecorationLayer::Brackets as usize, true);
        let pairs = backend
            .shared
            .uncovered(DecorationLayer::BracketMatch as usize, true);
        for layer in [search, brackets.unwrap(), pairs.unwrap()] {
            let layer = layer.into_iter().map(|item| (item.range, item.style));
            styles = combine_highlights(styles, layer).collect();
        }
        for (range, style) in styles {
            let is_found = found
                .iter()
                .any(|found| found.range.start <= range.start && range.end <= found.range.end);
            let drawn = (style.color, style.background_color);
            let expected = (Some(white()), Some(black()));
            assert_eq!(drawn == expected, is_found, "{}: {drawn:?}", &text[range]);
        }
    }

    /// Dekorasi yang tertutup hasil pencarian kembali saat hasilnya pindah atau
    /// hilang.
    #[gpui_kit::test]
    fn covered_decorations_come_back(cx: &mut TestAppContext) {
        let (backend, vcx) = open(cx, TEXT);
        let all: Vec<_> = brackets(TEXT).into_iter().map(|item| item.range).collect();
        let layers = [DecorationLayer::Brackets, DecorationLayer::BracketMatch];
        for layer in layers {
            vcx.update(|_, cx| backend.set_decorations(layer, &brackets(TEXT), cx));
        }
        for (pattern, covered) in [("(a", 0..1), ("a)", 1..2), (") { b(", 1..4), ("b", 0..0)] {
            let found = places(TEXT, pattern);
            let found = found
                .into_iter()
                .map(|range| decoration(range, white(), None));
            let found: Vec<_> = found.collect();
            vcx.update(|_, cx| backend.set_decorations(DecorationLayer::Search, &found, cx));
            let mut expected = all.clone();
            expected.drain(covered);
            for layer in layers {
                assert_eq!(shown(&backend, layer, vcx), expected, "{pattern}");
            }
        }
        vcx.update(|_, cx| backend.set_decorations(DecorationLayer::Search, &[], cx));
        for layer in layers {
            assert_eq!(shown(&backend, layer, vcx), all);
        }
    }

    /// Kurung sebuah file bisa selesai dihitung sebelum file itu digambar, dan
    /// highlighter-nya baru dibuat saat digambar.
    #[gpui_kit::test]
    fn decorations_set_before_the_first_frame_are_covered(cx: &mut TestAppContext) {
        let (backend, vcx) = open(cx, "");
        vcx.update(|window, cx| {
            backend.set_text(TEXT, LanguageId::Rust, window, cx);
            backend.set_decorations(DecorationLayer::Brackets, &brackets(TEXT), cx);
        });
        vcx.run_until_parked();
        let found = decoration(3..5, white(), None);
        for (found, is_shown) in [(vec![found], false), (vec![], true)] {
            vcx.update(|_, cx| backend.set_decorations(DecorationLayer::Search, &found, cx));
            let brackets = shown(&backend, DecorationLayer::Brackets, vcx);
            assert_eq!(brackets.contains(&(3..4)), is_shown);
        }
    }

    /// Sesudah teksnya diubah, dekorasi yang terpasang bergeser bersamanya dan
    /// letak yang lama tidak dipakai lagi.
    #[gpui_kit::test]
    fn edits_move_what_is_shown(cx: &mut TestAppContext) {
        let (backend, vcx) = open(cx, TEXT);
        let found = decoration(3..5, white(), None);
        vcx.update(|window, cx| {
            backend.set_decorations(DecorationLayer::Brackets, &brackets(TEXT), cx);
            backend.set_decorations(DecorationLayer::Search, &[found], cx);
            backend.replace_range(0..0, "xx ", window, cx);
        });
        vcx.run_until_parked();
        assert!(backend.shared.found.borrow().iter().eq([&(6..8)]));
        let moved = shown(&backend, DecorationLayer::Brackets, vcx);
        assert_eq!(moved.first(), Some(&(8..9)));
        vcx.update(|_, cx| backend.set_decorations(DecorationLayer::Search, &[], cx));
        assert_eq!(shown(&backend, DecorationLayer::Brackets, vcx), moved);
    }
}
