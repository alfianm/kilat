//! Modul payment.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Payment {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Payment {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Payment]) -> HashMap<u64, &Payment> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Payment::new(1, "a"), Payment::new(2, "b")];
        assert_eq!(Payment::index(&items).len(), 2);
    }
}
