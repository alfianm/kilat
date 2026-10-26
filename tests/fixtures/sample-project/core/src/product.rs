//! Modul product.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Product {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Product]) -> HashMap<u64, &Product> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Product::new(1, "a"), Product::new(2, "b")];
        assert_eq!(Product::index(&items).len(), 2);
    }
}
