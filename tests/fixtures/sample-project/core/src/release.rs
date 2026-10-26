//! Modul release.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Release {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Release]) -> HashMap<u64, &Release> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Release::new(1, "a"), Release::new(2, "b")];
        assert_eq!(Release::index(&items).len(), 2);
    }
}
