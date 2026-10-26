//! Modul address.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Address {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Address {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Address]) -> HashMap<u64, &Address> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Address::new(1, "a"), Address::new(2, "b")];
        assert_eq!(Address::index(&items).len(), 2);
    }
}
