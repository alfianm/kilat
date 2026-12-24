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
    Editor, EditorState, InputEdit, InputEvent, Position, TabSize, TextDecoration,
    TextDecorationCollection,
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
    /// Terurut, termasuk yang sedang tertutup.
    all: Vec<Decoration>,
    /// Ada yang sedang tertutup hasil pencarian.
    covered: bool,
}

/// Dipakai bersama [`CodeEditorBackend`] dan highlighter-nya.
///
/// Kalau beberapa gaya bertumpuk, pustaka tidak menentukan warna mana yang
/// menang. Padahal tulisan hasil pencarian harus terbaca di atas latarnya, dan
/// kurung memakai warna kedalamannya. Jadi di keduanya highlighter tidak memberi
/// warna, dan di dalam hasil pencarian dekorasi lapisan lain tidak dipasang.
#[derive(Default)]
pub(crate) struct Shared {
    /// Letak hasil pencarian yang tampil, terurut.
    pub(crate) found: RefCell<Vec<Range<usize>>>,
    layers: RefCell<[Layer; 2]>,
    /// Ada dekorasi terpasang yang melebar karena teksnya diganti.
    stretched: Cell<bool>,
}

/// Ada hasil pencarian `found` yang mengenai `range`.
fn covers(found: &[Range<usize>], range: &Range<usize>) -> bool {
    let next = found.partition_point(|found| found.end <= range.start);
    found.get(next).is_some_and(|found| found.start < range.end)
}

impl Shared {
    /// Geser letak yang tersimpan mengikuti `edit`, seperti pustaka menggeser
    /// dekorasi yang terpasang. Dekorasi di teks yang diganti dibuang, karena
    /// pustaka melebarkannya menjadi seluruh teks penggantinya. Yang tertutup
    /// juga dibuang, sampai penggantinya selesai dihitung.
    pub(crate) fn text_changed(&self, edit: &InputEdit) {
        let found = self.found.borrow();
        for layer in self.layers.borrow_mut().iter_mut() {
            if std::mem::take(&mut layer.covered) {
                layer.all.retain(|item| !covers(&found, &item.range));
            }
            let shown = layer.all.len();
            layer.all.retain_mut(|decoration| {
                let range = &mut decoration.range;
                if range.start < edit.old_end_byte {
                    return range.end <= edit.start_byte;
                }
                let shift = |offset: usize| offset - edit.old_end_byte + edit.new_end_byte;
                *range = shift(range.start)..shift(range.end);
                true
            });
            // Kalau teksnya hanya dihapus, pustaka juga membuangnya, karena
            // kurung hanya satu byte.
            if layer.all.len() < shown && edit.start_byte < edit.new_end_byte {
                self.stretched.set(true);
            }
        }
    }

    /// Letak kurung berwarna di `range`, terurut.
    pub(crate) fn brackets_in(&self, range: &Range<usize>) -> Vec<Range<usize>> {
        let all = &self.layers.borrow()[DecorationLayer::Brackets as usize].all;
        let first = all.partition_point(|bracket| bracket.range.end <= range.start);
        let places = all[first..].iter().map(|bracket| bracket.range.clone());
        places.take_while(|place| place.start < range.end).collect()
    }

    /// Dekorasi `layer` yang tidak tertutup hasil pencarian, atau `None` kalau
    /// yang terpasang masih sama. `replaced` kalau isi lapisannya baru.
    fn uncovered(&self, layer: usize, replaced: bool) -> Option<Vec<TextDecoration>> {
        let found = self.found.borrow();
        let is_covered = |decoration: &&Decoration| covers(&found, &decoration.range);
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
        let backend = self.clone();
        let restyle = canvas(
            move |_, _, cx| {
                let style = editor_style(cx);
                let state = &backend.state;
                state.update(cx, |state, _| state.set_editor_style(style));
                // Hasil pencarian ikut bergeser saat teksnya diubah.
                let found = &backend.decorations[DecorationLayer::Search as usize];
                backend.shared.found.replace(found.get_ranges(cx));
                if backend.shared.stretched.take() {
                    backend.show_uncovered(DecorationLayer::BracketMatch, true, cx);
                    backend.show_uncovered(DecorationLayer::Brackets, true, cx);
                }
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
            let mut all = decorations.to_vec();
            all.sort_unstable_by_key(|decoration| decoration.range.start);
            self.shared.layers.borrow_mut()[layer as usize].all = all;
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
    use std::{collections::BTreeMap, fs, iter, ops::Range, path::Path, rc::Rc};

    use gpui_kit::component::input::{HighlightStyleResolver, InputHighlighter};
    use gpui_kit::{
        Context, HighlightStyle, Hsla, IntoElement, Render, TestAppContext, VisualTestContext,
        Window, black, blue, combine_highlights, green, px, red, white, yellow,
    };
    use kilat_syntax::{LanguageId, language};

    use super::{
        CodeEditorBackend, Decoration, DecorationLayer, EditorBackend as _, EditorOptions, Shared,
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

    /// Highlighter baru untuk teks `backend` yang sekarang.
    fn highlighter(
        backend: &CodeEditorBackend,
        language: &str,
        shared: Rc<Shared>,
        vcx: &mut VisualTestContext,
    ) -> Box<dyn InputHighlighter> {
        vcx.update(|window, cx| {
            let mut highlighter = highlighter_factory(shared)(language).unwrap();
            backend.state.update(cx, |state, cx| {
                highlighter.update(None, &state.text().clone(), false, window, cx);
            });
            highlighter
        })
    }

    /// AC T32: di contoh semua bahasa dan di setiap posisi gulir, kurung
    /// tergambar dengan warnanya sendiri dan latar pasangan di kursor, huruf lain
    /// dengan warna tokennya. Sesudah teksnya diubah atau dimuat ulang, warna
    /// kurung ikut bergeser dan tidak ada lagi di teks yang diganti. Gayanya
    /// digabungkan dengan fungsi dan urutan yang sama dengan pustaka.
    #[gpui_kit::test]
    fn brackets_keep_their_own_colors(cx: &mut TestAppContext) {
        const LINES: usize = 20;
        let (backend, vcx) = open(cx, "");
        let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
        // Jumlah huruf yang salah warna dan kurung yang terlihat, per bahasa.
        let mut wrong = BTreeMap::new();
        let mut seen = BTreeMap::new();
        let mut unmatched_seen = 0;
        for language in language::all() {
            if !language.has_grammar() || language.hidden {
                continue;
            }
            let files = fs::read_dir(samples.join(language.name)).unwrap();
            let mut files = files.map(|file| file.unwrap().path());
            let sample = files.find(|path| path.extension() != Some("golden".as_ref()));
            // Kurung terakhir tidak punya pasangan.
            let text = fs::read_to_string(sample.unwrap()).unwrap() + ")\n";
            let found = kilat_syntax::brackets(language.id, &text).unwrap();
            unmatched_seen += found.unmatched.len();
            let pairs = found.pairs.iter().flat_map(|pair| {
                let color = [green(), red(), yellow()][pair.depth % 3];
                [&pair.open, &pair.close].map(|range| decoration(range.clone(), color, None))
            });
            let unmatched = found.unmatched.iter();
            let unmatched = unmatched.map(|range| decoration(range.clone(), white(), None));
            let brackets: Vec<_> = pairs.chain(unmatched).collect();
            let mut sorted = brackets.clone();
            sorted.sort_by_key(|bracket| bracket.range.start);
            let mut neighbors = sorted.windows(2);
            let apart = neighbors.all(|two| two[0].range.end <= two[1].range.start);
            assert!(apart, "{}: satu kurung punya dua warna", language.name);

            // Baris di tengah disisipi, dihapus awalnya, lalu diganti seperti
            // oleh Cmd+/.
            let middle = sorted[sorted.len() / 2].range.clone();
            let start = text[..middle.start].rfind('\n').map_or(0, |end| end + 1);
            let end = middle.end + text[middle.end..].find('\n').unwrap();
            let commented = format!("// {}", &text[start..end]);
            let edits = [
                (0..0, ""),
                (start..start, "\n"),
                (start..middle.end, ""),
                (start..end, &commented),
            ];
            for (edited, inserted) in edits {
                vcx.update(|window, cx| backend.set_text(&text, language.id, window, cx));
                let old = shown(&backend, DecorationLayer::Brackets, vcx);
                assert!(old.is_empty(), "{}: {old:?}", language.name);
                vcx.update(|_, cx| {
                    backend.set_decorations(DecorationLayer::Brackets, &brackets, cx);
                });
                vcx.update(|window, cx| {
                    backend.replace_range(edited.clone(), inserted, window, cx);
                });
                vcx.run_until_parked();
                let text = vcx.update(|_, cx| backend.text(cx));
                let kept = sorted.iter().filter_map(|bracket| {
                    let Range { start, end } = bracket.range;
                    if end <= edited.start {
                        return Some((start..end, bracket.style()));
                    }
                    let start = start.checked_sub(edited.end)? + edited.start + inserted.len();
                    Some((start..start + bracket.range.len(), bracket.style()))
                });
                let brackets: Vec<_> = kept.collect();
                let places: Vec<_> = brackets.iter().map(|(place, _)| place.clone()).collect();
                let installed = shown(&backend, DecorationLayer::Brackets, vcx);
                assert_eq!(installed, places, "{}: {inserted:?}", language.name);

                let mut expected = vec![(None, None); text.len()];
                let plain = highlighter(&backend, language.name, Rc::default(), vcx);
                let tokens = plain.styles(&(0..text.len()), &Blue);
                for (place, style) in tokens {
                    expected[place].fill((style.color, None));
                }
                for (place, style) in &brackets {
                    expected[place.clone()].fill((style.color, Some(black())));
                }

                let highlighter = highlighter(&backend, language.name, backend.shared.clone(), vcx);
                let starts = text.match_indices('\n').map(|(end, _)| end + 1);
                let starts: Vec<_> = iter::once(0).chain(starts).collect();
                for (line, start) in starts.iter().enumerate() {
                    let range = *start..*starts.get(line + LINES).unwrap_or(&text.len());
                    let visible = brackets
                        .iter()
                        .filter(|(place, _)| range.contains(&place.start));
                    let visible: Vec<_> = visible.cloned().collect();
                    *seen.entry(language.name).or_insert(0) += visible.len();
                    let matched = visible.iter().map(|(place, _)| {
                        let background_color = Some(black());
                        let style = HighlightStyle {
                            background_color,
                            ..Default::default()
                        };
                        (place.clone(), style)
                    });
                    let matched: Vec<_> = matched.collect();
                    let drawn = combine_highlights(highlighter.styles(&range, &Blue), visible);
                    for (place, style) in combine_highlights(drawn, matched) {
                        let style = (style.color, style.background_color);
                        let differs = expected[place].iter().filter(|own| **own != style);
                        *wrong.entry(language.name).or_insert(0) += differs.count();
                    }
                }
            }
        }
        assert!(seen["rust"] > 0 && seen["typescript"] > 0, "{seen:?}");
        assert!(unmatched_seen > 0);
        wrong.retain(|_, count| *count > 0);
        assert!(wrong.is_empty(), "salah: {wrong:?} dari {seen:?}");
    }

    /// Edit dari beberapa kursor datang sekaligus, dan letak setiap edit sudah
    /// memperhitungkan edit sebelumnya.
    #[gpui_kit::test]
    fn edits_from_many_cursors_move_brackets(cx: &mut TestAppContext) {
        let (backend, vcx) = open(cx, TEXT);
        vcx.update(|window, cx| {
            backend.set_decorations(DecorationLayer::Brackets, &brackets(TEXT), cx);
            backend.select_range(4..5, window, cx);
            backend.add_selection(9..13, cx);
        });
        vcx.simulate_input("xy");
        let text = vcx.update(|_, cx| backend.text(cx));
        assert_eq!(text, "if (xy) { xy; }\n");
        let expected: Vec<_> = brackets(&text).into_iter().map(|item| item.range).collect();
        assert_eq!(shown(&backend, DecorationLayer::Brackets, vcx), expected);
        assert_eq!(backend.shared.brackets_in(&(0..text.len())), expected);

        vcx.simulate_keystrokes("cmd-z cmd-z");
        assert_eq!(vcx.update(|_, cx| backend.text(cx)), TEXT);
        // `(c)` ikut diganti tadi, jadi baru berwarna sesudah dihitung ulang.
        let expected = [3..4, 5..6, 7..8, 15..16];
        assert_eq!(shown(&backend, DecorationLayer::Brackets, vcx), expected);
        assert_eq!(backend.shared.brackets_in(&(0..TEXT.len())), expected);
    }

    /// Setiap huruf hasil pencarian memakai warna hasil itu, meskipun di sana
    /// juga ada warna sintaks, warna kurung, dan latar pasangan kurung. Gayanya
    /// digabungkan dengan fungsi dan urutan yang sama dengan pustaka.
    #[gpui_kit::test]
    fn found_text_keeps_its_own_colors(cx: &mut TestAppContext) {
        let text = TEXT.repeat(100);
        let (backend, vcx) = open(cx, &text);
        let highlighter = highlighter(&backend, "rust", backend.shared.clone(), vcx);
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
