//! Modul coupon.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Coupon {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Coupon {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Coupon]) -> HashMap<u64, &Coupon> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Coupon::new(1, "a"), Coupon::new(2, "b")];
        assert_eq!(Coupon::index(&items).len(), 2);
    }
}
