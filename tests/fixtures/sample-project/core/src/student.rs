//! Modul student.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Student {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Student {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Student]) -> HashMap<u64, &Student> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Student::new(1, "a"), Student::new(2, "b")];
        assert_eq!(Student::index(&items).len(), 2);
    }
}
