//! `kilat-editor`: editor kode di balik trait [`EditorBackend`] (ADR-2).
//! Implementasi v1 memakai `EditorState`/`Editor` gpui-component; bagian lain
//! Kilat hanya melihat trait ini sehingga backend bisa diganti tanpa menyentuh
//! workspace, search, tema, atau config.

mod backend;
mod file;
mod highlighter;
pub mod ops;
mod registry;

pub use backend::{
    CodeEditorBackend, CursorPosition, Decoration, DecorationLayer, EditorBackend, EditorOptions,
};
pub use file::{
    HARD_LIMIT_BYTES, LoadError, LoadedFile, SaveError, disk_mtime, load_file, save_file,
};
pub use highlighter::{KilatHighlighter, SYNC_PARSE_MAX_BYTES, highlighter_factory};
pub use registry::register_languages;

#[cfg(test)]
mod tests;
