//! Modul report.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Report {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Report]) -> HashMap<u64, &Report> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Report::new(1, "a"), Report::new(2, "b")];
        assert_eq!(Report::index(&items).len(), 2);
    }
}
