//! Modul course.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Course {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Course]) -> HashMap<u64, &Course> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Course::new(1, "a"), Course::new(2, "b")];
        assert_eq!(Course::index(&items).len(), 2);
    }
}
