//! Trait `EditorBackend` dan implementasinya di atas `EditorState`
//! gpui-component.

use std::{cell::Cell, ops::Range, rc::Rc};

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

/// Lapisan dekorasi. Lapisan yang lebih awal menang saat tumpang tindih.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecorationLayer {
    /// Highlight pasangan kurung di posisi kursor (background).
    BracketMatch = 0,
    /// Warna kurung bergilir dan kurung tanpa pasangan.
    Brackets = 1,
    /// Hasil find in file (background).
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
}

impl CodeEditorBackend {
    pub fn new(options: &EditorOptions, window: &mut Window, cx: &mut App) -> Self {
        crate::register_languages();
        let options = options.clone();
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
            state.set_highlighter_factory(crate::highlighter_factory(), cx);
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
        }
    }

    /// Entity mentah, hanya untuk test dan integrasi khusus backend.
    pub fn state(&self) -> &Entity<EditorState> {
        &self.state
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
        let state = self.state.clone();
        let restyle = canvas(
            move |_, _, cx| {
                let style = editor_style(cx);
                state.update(cx, |state, _| state.set_editor_style(style));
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

    fn set_decorations(&self, layer: DecorationLayer, decorations: &[Decoration], cx: &mut App) {
        let decorations = decorations
            .iter()
            .map(Decoration::to_text_decoration)
            .collect();
        self.decorations[layer as usize].set(decorations, cx);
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
