//! Modul category.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Category {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Category]) -> HashMap<u64, &Category> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Category::new(1, "a"), Category::new(2, "b")];
        assert_eq!(Category::index(&items).len(), 2);
    }
}
