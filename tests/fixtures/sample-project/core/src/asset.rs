//! Modul asset.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Asset {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Asset]) -> HashMap<u64, &Asset> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Asset::new(1, "a"), Asset::new(2, "b")];
        assert_eq!(Asset::index(&items).len(), 2);
    }
}
