//! Modul invoice.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Invoice {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Invoice {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Invoice]) -> HashMap<u64, &Invoice> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Invoice::new(1, "a"), Invoice::new(2, "b")];
        assert_eq!(Invoice::index(&items).len(), 2);
    }
}
