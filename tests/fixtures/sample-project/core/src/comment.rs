//! Modul comment.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Comment {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Comment {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Comment]) -> HashMap<u64, &Comment> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Comment::new(1, "a"), Comment::new(2, "b")];
        assert_eq!(Comment::index(&items).len(), 2);
    }
}
