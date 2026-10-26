//! Modul task.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Task {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Task]) -> HashMap<u64, &Task> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Task::new(1, "a"), Task::new(2, "b")];
        assert_eq!(Task::index(&items).len(), 2);
    }
}
