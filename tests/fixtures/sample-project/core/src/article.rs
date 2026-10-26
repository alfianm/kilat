//! Modul article.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Article {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Article {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Article]) -> HashMap<u64, &Article> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Article::new(1, "a"), Article::new(2, "b")];
        assert_eq!(Article::index(&items).len(), 2);
    }
}
