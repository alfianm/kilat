//! Modul order.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Order {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Order]) -> HashMap<u64, &Order> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Order::new(1, "a"), Order::new(2, "b")];
        assert_eq!(Order::index(&items).len(), 2);
    }
}
