//! `kilat-syntax`: registry bahasa, grammar tree-sitter yang di-link statis,
//! query highlight/injection/bracket, dan pemetaan capture → scope tema.

mod brackets;
mod highlight;
pub mod language;
mod scope;

pub use brackets::{BracketPair, Brackets, brackets};
pub use highlight::{Span, SyntaxSnapshot, highlight, parse, prepare};
pub use language::{
    Language, LanguageId, all as all_languages, by_name, detect, detect_with_first_line,
};
pub use scope::{Scope, scope_for_capture};
pub use tree_sitter::{InputEdit, Point};

#[derive(Debug, thiserror::Error)]
pub enum SyntaxError {
    #[error("bahasa {0:?} tidak punya grammar")]
    NoGrammar(LanguageId),
    #[error("query {language:?} tidak valid: {message}")]
    Query {
        language: LanguageId,
        message: String,
    },
    #[error("parse gagal: {0}")]
    Parse(String),
}

#[cfg(test)]
mod tests;
