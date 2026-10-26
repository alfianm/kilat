//! Contoh Rust untuk golden test.
use std::collections::HashMap;

/// Konstanta ukuran.
pub const MAX_ITEMS: usize = 42;

#[derive(Debug, Clone)]
pub struct User<'a> {
    pub name: &'a str,
    age: u8,
}

impl<'a> User<'a> {
    pub fn new(name: &'a str, age: u8) -> Self {
        Self { name, age }
    }

    fn greet(&self) -> String {
        let label = if self.age > 17 { "dewasa" } else { "anak" };
        format!("halo {} ({label})\n", self.name)
    }
}

fn main() {
    let mut map: HashMap<String, Vec<u32>> = HashMap::new();
    map.insert("a".to_string(), vec![1, 2, 3]);
    let user = User::new("Alfian", 30);
    println!("{}", user.greet()); // komentar "dengan kutip (bukan kurung)"
    let _ok = true && MAX_ITEMS >= 0x2A;
}
