//! Modul team.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Team {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Team {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Team]) -> HashMap<u64, &Team> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Team::new(1, "a"), Team::new(2, "b")];
        assert_eq!(Team::index(&items).len(), 2);
    }
}
