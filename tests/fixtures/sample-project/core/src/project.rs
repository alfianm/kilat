//! Modul project.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Project {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Project]) -> HashMap<u64, &Project> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Project::new(1, "a"), Project::new(2, "b")];
        assert_eq!(Project::index(&items).len(), 2);
    }
}
