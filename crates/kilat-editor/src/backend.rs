//! Trait `EditorBackend` dan implementasinya di atas `EditorState`
//! gpui-component.

use std::{cell::Cell, rc::Rc};

use gpui_kit::component::input::{Editor, EditorState, InputEvent, Position, TabSize};
use gpui_kit::*;
use kilat_syntax::LanguageId;

/// Posisi kursor 0-based: baris dan kolom (karakter UTF-16 seperti LSP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CursorPosition {
    pub line: u32,
    pub column: u32,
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
}

/// Backend v1: `EditorState` + `Editor` dari gpui-component.
#[derive(Clone)]
pub struct CodeEditorBackend {
    state: Entity<EditorState>,
    read_only: Rc<Cell<bool>>,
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
        });
        Self {
            state,
            read_only: Rc::new(Cell::new(false)),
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
        Editor::new(&self.state)
            .readonly(self.is_read_only(cx))
            .bordered(false)
            .appearance(false)
            .p_0()
            .h(relative(1.))
            .font_family(font_family)
            .text_size(font_size)
            .into_any_element()
    }

    fn on_change(&self, callback: Box<dyn Fn(&mut App)>, cx: &mut App) -> Subscription {
        cx.subscribe(&self.state, move |_, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                callback(cx);
            }
        })
    }
}
