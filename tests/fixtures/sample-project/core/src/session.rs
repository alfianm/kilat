//! Modul session.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}

impl Session {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), tags: Vec::new() }
    }

    pub fn index(items: &[Session]) -> HashMap<u64, &Session> {
        items.iter().map(|item| (item.id, item)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let items = vec![Session::new(1, "a"), Session::new(2, "b")];
        assert_eq!(Session::index(&items).len(), 2);
    }
}
