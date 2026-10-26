//! Modul ticket.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Ticket {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Ticket {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Ticket]) -> HashMap<u64, &Ticket> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Ticket::new(1, "a"), Ticket::new(2, "b")];
        assert_eq!(Ticket::index(&items).len(), 2);
    }
}
