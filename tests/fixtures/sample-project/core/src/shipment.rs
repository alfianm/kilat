//! Modul shipment.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Shipment {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Shipment {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Shipment]) -> HashMap<u64, &Shipment> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Shipment::new(1, "a"), Shipment::new(2, "b")];
        assert_eq!(Shipment::index(&items).len(), 2);
    }
}
