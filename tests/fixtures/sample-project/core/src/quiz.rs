//! Modul quiz.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Quiz {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Quiz {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Quiz]) -> HashMap<u64, &Quiz> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Quiz::new(1, "a"), Quiz::new(2, "b")];
        assert_eq!(Quiz::index(&items).len(), 2);
    }
}
