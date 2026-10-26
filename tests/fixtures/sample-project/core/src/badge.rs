//! Modul badge.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Badge {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Badge {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Badge]) -> HashMap<u64, &Badge> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Badge::new(1, "a"), Badge::new(2, "b")];
        assert_eq!(Badge::index(&items).len(), 2);
    }
}
