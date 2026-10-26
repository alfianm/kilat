//! `kilat-search`: find/replace di dalam satu file (T10) dan find in project
//! (T13).

mod find;

pub use find::{Matches, SearchError, SearchQuery, find_all, replace_all, replacement_for};
