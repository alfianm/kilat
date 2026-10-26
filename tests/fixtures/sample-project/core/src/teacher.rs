//! Modul teacher.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Teacher {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Teacher {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Teacher]) -> HashMap<u64, &Teacher> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Teacher::new(1, "a"), Teacher::new(2, "b")];
        assert_eq!(Teacher::index(&items).len(), 2);
    }
}
