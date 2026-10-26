//! Modul lesson.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Lesson {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Lesson {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Lesson]) -> HashMap<u64, &Lesson> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Lesson::new(1, "a"), Lesson::new(2, "b")];
        assert_eq!(Lesson::index(&items).len(), 2);
    }
}
