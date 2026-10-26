//! File besar untuk benchmark parse + highlight (10.000 baris).

/// Struct nomor 0.
#[derive(Debug, Clone, Default)]
pub struct Item0 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item0 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 1.
#[derive(Debug, Clone, Default)]
pub struct Item1 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item1 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 2.
#[derive(Debug, Clone, Default)]
pub struct Item2 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item2 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 3.
#[derive(Debug, Clone, Default)]
pub struct Item3 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item3 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 4.
#[derive(Debug, Clone, Default)]
pub struct Item4 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item4 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 5.
#[derive(Debug, Clone, Default)]
pub struct Item5 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item5 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 6.
#[derive(Debug, Clone, Default)]
pub struct Item6 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item6 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 7.
#[derive(Debug, Clone, Default)]
pub struct Item7 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item7 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 8.
#[derive(Debug, Clone, Default)]
pub struct Item8 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item8 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 9.
#[derive(Debug, Clone, Default)]
pub struct Item9 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item9 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 10.
#[derive(Debug, Clone, Default)]
pub struct Item10 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item10 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 11.
#[derive(Debug, Clone, Default)]
pub struct Item11 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item11 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 12.
#[derive(Debug, Clone, Default)]
pub struct Item12 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item12 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 13.
#[derive(Debug, Clone, Default)]
pub struct Item13 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item13 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 14.
#[derive(Debug, Clone, Default)]
pub struct Item14 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item14 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 15.
#[derive(Debug, Clone, Default)]
pub struct Item15 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item15 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 16.
#[derive(Debug, Clone, Default)]
pub struct Item16 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item16 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 17.
#[derive(Debug, Clone, Default)]
pub struct Item17 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item17 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 18.
#[derive(Debug, Clone, Default)]
pub struct Item18 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item18 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 19.
#[derive(Debug, Clone, Default)]
pub struct Item19 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item19 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 20.
#[derive(Debug, Clone, Default)]
pub struct Item20 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item20 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 21.
#[derive(Debug, Clone, Default)]
pub struct Item21 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item21 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 22.
#[derive(Debug, Clone, Default)]
pub struct Item22 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item22 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 23.
#[derive(Debug, Clone, Default)]
pub struct Item23 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item23 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 24.
#[derive(Debug, Clone, Default)]
pub struct Item24 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item24 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 25.
#[derive(Debug, Clone, Default)]
pub struct Item25 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item25 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 26.
#[derive(Debug, Clone, Default)]
pub struct Item26 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item26 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 27.
#[derive(Debug, Clone, Default)]
pub struct Item27 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item27 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 28.
#[derive(Debug, Clone, Default)]
pub struct Item28 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item28 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 29.
#[derive(Debug, Clone, Default)]
pub struct Item29 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item29 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 30.
#[derive(Debug, Clone, Default)]
pub struct Item30 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item30 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 31.
#[derive(Debug, Clone, Default)]
pub struct Item31 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item31 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 32.
#[derive(Debug, Clone, Default)]
pub struct Item32 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item32 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 33.
#[derive(Debug, Clone, Default)]
pub struct Item33 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item33 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 34.
#[derive(Debug, Clone, Default)]
pub struct Item34 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item34 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 35.
#[derive(Debug, Clone, Default)]
pub struct Item35 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item35 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 36.
#[derive(Debug, Clone, Default)]
pub struct Item36 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item36 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 37.
#[derive(Debug, Clone, Default)]
pub struct Item37 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item37 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 38.
#[derive(Debug, Clone, Default)]
pub struct Item38 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item38 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 39.
#[derive(Debug, Clone, Default)]
pub struct Item39 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item39 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 40.
#[derive(Debug, Clone, Default)]
pub struct Item40 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item40 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 41.
#[derive(Debug, Clone, Default)]
pub struct Item41 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item41 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 42.
#[derive(Debug, Clone, Default)]
pub struct Item42 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item42 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 43.
#[derive(Debug, Clone, Default)]
pub struct Item43 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item43 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 44.
#[derive(Debug, Clone, Default)]
pub struct Item44 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item44 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 45.
#[derive(Debug, Clone, Default)]
pub struct Item45 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item45 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 46.
#[derive(Debug, Clone, Default)]
pub struct Item46 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item46 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 47.
#[derive(Debug, Clone, Default)]
pub struct Item47 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item47 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 48.
#[derive(Debug, Clone, Default)]
pub struct Item48 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item48 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 49.
#[derive(Debug, Clone, Default)]
pub struct Item49 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item49 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 50.
#[derive(Debug, Clone, Default)]
pub struct Item50 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item50 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 51.
#[derive(Debug, Clone, Default)]
pub struct Item51 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item51 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 52.
#[derive(Debug, Clone, Default)]
pub struct Item52 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item52 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 53.
#[derive(Debug, Clone, Default)]
pub struct Item53 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item53 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 54.
#[derive(Debug, Clone, Default)]
pub struct Item54 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item54 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 55.
#[derive(Debug, Clone, Default)]
pub struct Item55 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item55 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 56.
#[derive(Debug, Clone, Default)]
pub struct Item56 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item56 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 57.
#[derive(Debug, Clone, Default)]
pub struct Item57 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item57 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 58.
#[derive(Debug, Clone, Default)]
pub struct Item58 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item58 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 59.
#[derive(Debug, Clone, Default)]
pub struct Item59 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item59 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 60.
#[derive(Debug, Clone, Default)]
pub struct Item60 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item60 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 61.
#[derive(Debug, Clone, Default)]
pub struct Item61 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item61 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 62.
#[derive(Debug, Clone, Default)]
pub struct Item62 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item62 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 63.
#[derive(Debug, Clone, Default)]
pub struct Item63 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item63 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 64.
#[derive(Debug, Clone, Default)]
pub struct Item64 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item64 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 65.
#[derive(Debug, Clone, Default)]
pub struct Item65 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item65 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 66.
#[derive(Debug, Clone, Default)]
pub struct Item66 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item66 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 67.
#[derive(Debug, Clone, Default)]
pub struct Item67 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item67 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 68.
#[derive(Debug, Clone, Default)]
pub struct Item68 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item68 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 69.
#[derive(Debug, Clone, Default)]
pub struct Item69 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item69 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 70.
#[derive(Debug, Clone, Default)]
pub struct Item70 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item70 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 71.
#[derive(Debug, Clone, Default)]
pub struct Item71 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item71 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 72.
#[derive(Debug, Clone, Default)]
pub struct Item72 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item72 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 73.
#[derive(Debug, Clone, Default)]
pub struct Item73 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item73 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 74.
#[derive(Debug, Clone, Default)]
pub struct Item74 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item74 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 75.
#[derive(Debug, Clone, Default)]
pub struct Item75 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item75 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 76.
#[derive(Debug, Clone, Default)]
pub struct Item76 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item76 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 77.
#[derive(Debug, Clone, Default)]
pub struct Item77 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item77 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 78.
#[derive(Debug, Clone, Default)]
pub struct Item78 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item78 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 79.
#[derive(Debug, Clone, Default)]
pub struct Item79 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item79 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 80.
#[derive(Debug, Clone, Default)]
pub struct Item80 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item80 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 81.
#[derive(Debug, Clone, Default)]
pub struct Item81 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item81 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 82.
#[derive(Debug, Clone, Default)]
pub struct Item82 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item82 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 83.
#[derive(Debug, Clone, Default)]
pub struct Item83 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item83 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 84.
#[derive(Debug, Clone, Default)]
pub struct Item84 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item84 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 85.
#[derive(Debug, Clone, Default)]
pub struct Item85 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item85 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 86.
#[derive(Debug, Clone, Default)]
pub struct Item86 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item86 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 87.
#[derive(Debug, Clone, Default)]
pub struct Item87 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item87 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 88.
#[derive(Debug, Clone, Default)]
pub struct Item88 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item88 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 89.
#[derive(Debug, Clone, Default)]
pub struct Item89 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item89 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 90.
#[derive(Debug, Clone, Default)]
pub struct Item90 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item90 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 91.
#[derive(Debug, Clone, Default)]
pub struct Item91 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item91 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 92.
#[derive(Debug, Clone, Default)]
pub struct Item92 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item92 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 93.
#[derive(Debug, Clone, Default)]
pub struct Item93 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item93 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 94.
#[derive(Debug, Clone, Default)]
pub struct Item94 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item94 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 95.
#[derive(Debug, Clone, Default)]
pub struct Item95 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item95 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 96.
#[derive(Debug, Clone, Default)]
pub struct Item96 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item96 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 97.
#[derive(Debug, Clone, Default)]
pub struct Item97 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item97 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 98.
#[derive(Debug, Clone, Default)]
pub struct Item98 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item98 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 99.
#[derive(Debug, Clone, Default)]
pub struct Item99 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item99 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 100.
#[derive(Debug, Clone, Default)]
pub struct Item100 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item100 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 101.
#[derive(Debug, Clone, Default)]
pub struct Item101 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item101 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 102.
#[derive(Debug, Clone, Default)]
pub struct Item102 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item102 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 103.
#[derive(Debug, Clone, Default)]
pub struct Item103 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item103 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 104.
#[derive(Debug, Clone, Default)]
pub struct Item104 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item104 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 105.
#[derive(Debug, Clone, Default)]
pub struct Item105 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item105 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 106.
#[derive(Debug, Clone, Default)]
pub struct Item106 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item106 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 107.
#[derive(Debug, Clone, Default)]
pub struct Item107 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item107 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 108.
#[derive(Debug, Clone, Default)]
pub struct Item108 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item108 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 109.
#[derive(Debug, Clone, Default)]
pub struct Item109 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item109 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 110.
#[derive(Debug, Clone, Default)]
pub struct Item110 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item110 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 111.
#[derive(Debug, Clone, Default)]
pub struct Item111 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item111 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 112.
#[derive(Debug, Clone, Default)]
pub struct Item112 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item112 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 113.
#[derive(Debug, Clone, Default)]
pub struct Item113 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item113 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 114.
#[derive(Debug, Clone, Default)]
pub struct Item114 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item114 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 115.
#[derive(Debug, Clone, Default)]
pub struct Item115 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item115 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 116.
#[derive(Debug, Clone, Default)]
pub struct Item116 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item116 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 117.
#[derive(Debug, Clone, Default)]
pub struct Item117 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item117 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 118.
#[derive(Debug, Clone, Default)]
pub struct Item118 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item118 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 119.
#[derive(Debug, Clone, Default)]
pub struct Item119 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item119 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 120.
#[derive(Debug, Clone, Default)]
pub struct Item120 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item120 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 121.
#[derive(Debug, Clone, Default)]
pub struct Item121 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item121 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 122.
#[derive(Debug, Clone, Default)]
pub struct Item122 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item122 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 123.
#[derive(Debug, Clone, Default)]
pub struct Item123 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item123 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 124.
#[derive(Debug, Clone, Default)]
pub struct Item124 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item124 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 125.
#[derive(Debug, Clone, Default)]
pub struct Item125 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item125 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 126.
#[derive(Debug, Clone, Default)]
pub struct Item126 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item126 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 127.
#[derive(Debug, Clone, Default)]
pub struct Item127 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item127 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 128.
#[derive(Debug, Clone, Default)]
pub struct Item128 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item128 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 129.
#[derive(Debug, Clone, Default)]
pub struct Item129 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item129 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 130.
#[derive(Debug, Clone, Default)]
pub struct Item130 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item130 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 131.
#[derive(Debug, Clone, Default)]
pub struct Item131 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item131 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 132.
#[derive(Debug, Clone, Default)]
pub struct Item132 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item132 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 133.
#[derive(Debug, Clone, Default)]
pub struct Item133 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item133 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 134.
#[derive(Debug, Clone, Default)]
pub struct Item134 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item134 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 135.
#[derive(Debug, Clone, Default)]
pub struct Item135 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item135 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 136.
#[derive(Debug, Clone, Default)]
pub struct Item136 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item136 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 137.
#[derive(Debug, Clone, Default)]
pub struct Item137 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item137 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 138.
#[derive(Debug, Clone, Default)]
pub struct Item138 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item138 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 139.
#[derive(Debug, Clone, Default)]
pub struct Item139 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item139 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 140.
#[derive(Debug, Clone, Default)]
pub struct Item140 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item140 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 141.
#[derive(Debug, Clone, Default)]
pub struct Item141 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item141 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 142.
#[derive(Debug, Clone, Default)]
pub struct Item142 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item142 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 143.
#[derive(Debug, Clone, Default)]
pub struct Item143 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item143 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 144.
#[derive(Debug, Clone, Default)]
pub struct Item144 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item144 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 145.
#[derive(Debug, Clone, Default)]
pub struct Item145 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item145 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 146.
#[derive(Debug, Clone, Default)]
pub struct Item146 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item146 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 147.
#[derive(Debug, Clone, Default)]
pub struct Item147 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item147 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 148.
#[derive(Debug, Clone, Default)]
pub struct Item148 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item148 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 149.
#[derive(Debug, Clone, Default)]
pub struct Item149 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item149 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 150.
#[derive(Debug, Clone, Default)]
pub struct Item150 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item150 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 151.
#[derive(Debug, Clone, Default)]
pub struct Item151 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item151 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 152.
#[derive(Debug, Clone, Default)]
pub struct Item152 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item152 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 153.
#[derive(Debug, Clone, Default)]
pub struct Item153 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item153 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 154.
#[derive(Debug, Clone, Default)]
pub struct Item154 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item154 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 155.
#[derive(Debug, Clone, Default)]
pub struct Item155 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item155 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 156.
#[derive(Debug, Clone, Default)]
pub struct Item156 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item156 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 157.
#[derive(Debug, Clone, Default)]
pub struct Item157 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item157 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 158.
#[derive(Debug, Clone, Default)]
pub struct Item158 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item158 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 159.
#[derive(Debug, Clone, Default)]
pub struct Item159 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item159 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 160.
#[derive(Debug, Clone, Default)]
pub struct Item160 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item160 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 161.
#[derive(Debug, Clone, Default)]
pub struct Item161 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item161 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 162.
#[derive(Debug, Clone, Default)]
pub struct Item162 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item162 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 163.
#[derive(Debug, Clone, Default)]
pub struct Item163 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item163 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 164.
#[derive(Debug, Clone, Default)]
pub struct Item164 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item164 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 165.
#[derive(Debug, Clone, Default)]
pub struct Item165 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item165 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 166.
#[derive(Debug, Clone, Default)]
pub struct Item166 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item166 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 167.
#[derive(Debug, Clone, Default)]
pub struct Item167 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item167 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 168.
#[derive(Debug, Clone, Default)]
pub struct Item168 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item168 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 169.
#[derive(Debug, Clone, Default)]
pub struct Item169 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item169 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 170.
#[derive(Debug, Clone, Default)]
pub struct Item170 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item170 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 171.
#[derive(Debug, Clone, Default)]
pub struct Item171 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item171 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 172.
#[derive(Debug, Clone, Default)]
pub struct Item172 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item172 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 173.
#[derive(Debug, Clone, Default)]
pub struct Item173 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item173 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 174.
#[derive(Debug, Clone, Default)]
pub struct Item174 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item174 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 175.
#[derive(Debug, Clone, Default)]
pub struct Item175 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item175 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 176.
#[derive(Debug, Clone, Default)]
pub struct Item176 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item176 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 177.
#[derive(Debug, Clone, Default)]
pub struct Item177 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item177 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 178.
#[derive(Debug, Clone, Default)]
pub struct Item178 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item178 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 179.
#[derive(Debug, Clone, Default)]
pub struct Item179 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item179 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 180.
#[derive(Debug, Clone, Default)]
pub struct Item180 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item180 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 181.
#[derive(Debug, Clone, Default)]
pub struct Item181 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item181 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 182.
#[derive(Debug, Clone, Default)]
pub struct Item182 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item182 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 183.
#[derive(Debug, Clone, Default)]
pub struct Item183 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item183 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 184.
#[derive(Debug, Clone, Default)]
pub struct Item184 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item184 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 185.
#[derive(Debug, Clone, Default)]
pub struct Item185 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item185 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 186.
#[derive(Debug, Clone, Default)]
pub struct Item186 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item186 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 187.
#[derive(Debug, Clone, Default)]
pub struct Item187 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item187 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 188.
#[derive(Debug, Clone, Default)]
pub struct Item188 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item188 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 189.
#[derive(Debug, Clone, Default)]
pub struct Item189 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item189 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 190.
#[derive(Debug, Clone, Default)]
pub struct Item190 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item190 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 191.
#[derive(Debug, Clone, Default)]
pub struct Item191 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item191 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 192.
#[derive(Debug, Clone, Default)]
pub struct Item192 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item192 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 193.
#[derive(Debug, Clone, Default)]
pub struct Item193 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item193 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 194.
#[derive(Debug, Clone, Default)]
pub struct Item194 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item194 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 195.
#[derive(Debug, Clone, Default)]
pub struct Item195 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item195 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 196.
#[derive(Debug, Clone, Default)]
pub struct Item196 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item196 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 197.
#[derive(Debug, Clone, Default)]
pub struct Item197 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item197 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 198.
#[derive(Debug, Clone, Default)]
pub struct Item198 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item198 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 199.
#[derive(Debug, Clone, Default)]
pub struct Item199 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item199 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 200.
#[derive(Debug, Clone, Default)]
pub struct Item200 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item200 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 201.
#[derive(Debug, Clone, Default)]
pub struct Item201 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item201 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 202.
#[derive(Debug, Clone, Default)]
pub struct Item202 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item202 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 203.
#[derive(Debug, Clone, Default)]
pub struct Item203 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item203 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 204.
#[derive(Debug, Clone, Default)]
pub struct Item204 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item204 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 205.
#[derive(Debug, Clone, Default)]
pub struct Item205 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item205 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 206.
#[derive(Debug, Clone, Default)]
pub struct Item206 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item206 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 207.
#[derive(Debug, Clone, Default)]
pub struct Item207 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item207 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 208.
#[derive(Debug, Clone, Default)]
pub struct Item208 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item208 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 209.
#[derive(Debug, Clone, Default)]
pub struct Item209 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item209 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 210.
#[derive(Debug, Clone, Default)]
pub struct Item210 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item210 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 211.
#[derive(Debug, Clone, Default)]
pub struct Item211 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item211 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 212.
#[derive(Debug, Clone, Default)]
pub struct Item212 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item212 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 213.
#[derive(Debug, Clone, Default)]
pub struct Item213 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item213 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 214.
#[derive(Debug, Clone, Default)]
pub struct Item214 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item214 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 215.
#[derive(Debug, Clone, Default)]
pub struct Item215 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item215 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 216.
#[derive(Debug, Clone, Default)]
pub struct Item216 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item216 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 217.
#[derive(Debug, Clone, Default)]
pub struct Item217 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item217 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 218.
#[derive(Debug, Clone, Default)]
pub struct Item218 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item218 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 219.
#[derive(Debug, Clone, Default)]
pub struct Item219 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item219 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 220.
#[derive(Debug, Clone, Default)]
pub struct Item220 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item220 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 221.
#[derive(Debug, Clone, Default)]
pub struct Item221 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item221 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 222.
#[derive(Debug, Clone, Default)]
pub struct Item222 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item222 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 223.
#[derive(Debug, Clone, Default)]
pub struct Item223 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item223 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 224.
#[derive(Debug, Clone, Default)]
pub struct Item224 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item224 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 225.
#[derive(Debug, Clone, Default)]
pub struct Item225 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item225 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 226.
#[derive(Debug, Clone, Default)]
pub struct Item226 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item226 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 227.
#[derive(Debug, Clone, Default)]
pub struct Item227 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item227 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 228.
#[derive(Debug, Clone, Default)]
pub struct Item228 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item228 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 229.
#[derive(Debug, Clone, Default)]
pub struct Item229 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item229 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 230.
#[derive(Debug, Clone, Default)]
pub struct Item230 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item230 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 231.
#[derive(Debug, Clone, Default)]
pub struct Item231 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item231 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 232.
#[derive(Debug, Clone, Default)]
pub struct Item232 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item232 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 233.
#[derive(Debug, Clone, Default)]
pub struct Item233 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item233 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 234.
#[derive(Debug, Clone, Default)]
pub struct Item234 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item234 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 235.
#[derive(Debug, Clone, Default)]
pub struct Item235 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item235 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 236.
#[derive(Debug, Clone, Default)]
pub struct Item236 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item236 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 237.
#[derive(Debug, Clone, Default)]
pub struct Item237 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item237 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 238.
#[derive(Debug, Clone, Default)]
pub struct Item238 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item238 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 239.
#[derive(Debug, Clone, Default)]
pub struct Item239 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item239 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 240.
#[derive(Debug, Clone, Default)]
pub struct Item240 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item240 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 241.
#[derive(Debug, Clone, Default)]
pub struct Item241 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item241 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 242.
#[derive(Debug, Clone, Default)]
pub struct Item242 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item242 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 243.
#[derive(Debug, Clone, Default)]
pub struct Item243 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item243 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 244.
#[derive(Debug, Clone, Default)]
pub struct Item244 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item244 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 245.
#[derive(Debug, Clone, Default)]
pub struct Item245 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item245 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 246.
#[derive(Debug, Clone, Default)]
pub struct Item246 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item246 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 247.
#[derive(Debug, Clone, Default)]
pub struct Item247 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item247 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 248.
#[derive(Debug, Clone, Default)]
pub struct Item248 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item248 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 249.
#[derive(Debug, Clone, Default)]
pub struct Item249 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item249 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 250.
#[derive(Debug, Clone, Default)]
pub struct Item250 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item250 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 251.
#[derive(Debug, Clone, Default)]
pub struct Item251 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item251 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 252.
#[derive(Debug, Clone, Default)]
pub struct Item252 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item252 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 253.
#[derive(Debug, Clone, Default)]
pub struct Item253 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item253 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 254.
#[derive(Debug, Clone, Default)]
pub struct Item254 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item254 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 255.
#[derive(Debug, Clone, Default)]
pub struct Item255 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item255 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 256.
#[derive(Debug, Clone, Default)]
pub struct Item256 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item256 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 257.
#[derive(Debug, Clone, Default)]
pub struct Item257 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item257 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 258.
#[derive(Debug, Clone, Default)]
pub struct Item258 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item258 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 259.
#[derive(Debug, Clone, Default)]
pub struct Item259 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item259 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 260.
#[derive(Debug, Clone, Default)]
pub struct Item260 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item260 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 261.
#[derive(Debug, Clone, Default)]
pub struct Item261 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item261 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 262.
#[derive(Debug, Clone, Default)]
pub struct Item262 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item262 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 263.
#[derive(Debug, Clone, Default)]
pub struct Item263 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item263 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 264.
#[derive(Debug, Clone, Default)]
pub struct Item264 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item264 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 265.
#[derive(Debug, Clone, Default)]
pub struct Item265 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item265 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 266.
#[derive(Debug, Clone, Default)]
pub struct Item266 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item266 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 267.
#[derive(Debug, Clone, Default)]
pub struct Item267 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item267 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 268.
#[derive(Debug, Clone, Default)]
pub struct Item268 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item268 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 269.
#[derive(Debug, Clone, Default)]
pub struct Item269 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item269 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 270.
#[derive(Debug, Clone, Default)]
pub struct Item270 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item270 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 271.
#[derive(Debug, Clone, Default)]
pub struct Item271 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item271 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 272.
#[derive(Debug, Clone, Default)]
pub struct Item272 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item272 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 273.
#[derive(Debug, Clone, Default)]
pub struct Item273 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item273 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 274.
#[derive(Debug, Clone, Default)]
pub struct Item274 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item274 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 275.
#[derive(Debug, Clone, Default)]
pub struct Item275 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item275 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 276.
#[derive(Debug, Clone, Default)]
pub struct Item276 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item276 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 277.
#[derive(Debug, Clone, Default)]
pub struct Item277 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item277 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 278.
#[derive(Debug, Clone, Default)]
pub struct Item278 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item278 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 279.
#[derive(Debug, Clone, Default)]
pub struct Item279 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item279 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 280.
#[derive(Debug, Clone, Default)]
pub struct Item280 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item280 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 281.
#[derive(Debug, Clone, Default)]
pub struct Item281 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item281 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 282.
#[derive(Debug, Clone, Default)]
pub struct Item282 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item282 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 283.
#[derive(Debug, Clone, Default)]
pub struct Item283 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item283 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 284.
#[derive(Debug, Clone, Default)]
pub struct Item284 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item284 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 285.
#[derive(Debug, Clone, Default)]
pub struct Item285 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item285 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 286.
#[derive(Debug, Clone, Default)]
pub struct Item286 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item286 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 287.
#[derive(Debug, Clone, Default)]
pub struct Item287 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item287 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 288.
#[derive(Debug, Clone, Default)]
pub struct Item288 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item288 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 289.
#[derive(Debug, Clone, Default)]
pub struct Item289 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item289 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 290.
#[derive(Debug, Clone, Default)]
pub struct Item290 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item290 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 291.
#[derive(Debug, Clone, Default)]
pub struct Item291 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item291 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 292.
#[derive(Debug, Clone, Default)]
pub struct Item292 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item292 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 293.
#[derive(Debug, Clone, Default)]
pub struct Item293 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item293 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 294.
#[derive(Debug, Clone, Default)]
pub struct Item294 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item294 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 295.
#[derive(Debug, Clone, Default)]
pub struct Item295 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item295 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 296.
#[derive(Debug, Clone, Default)]
pub struct Item296 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item296 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 297.
#[derive(Debug, Clone, Default)]
pub struct Item297 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item297 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 298.
#[derive(Debug, Clone, Default)]
pub struct Item298 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item298 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 299.
#[derive(Debug, Clone, Default)]
pub struct Item299 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item299 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 300.
#[derive(Debug, Clone, Default)]
pub struct Item300 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item300 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 301.
#[derive(Debug, Clone, Default)]
pub struct Item301 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item301 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 302.
#[derive(Debug, Clone, Default)]
pub struct Item302 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item302 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 303.
#[derive(Debug, Clone, Default)]
pub struct Item303 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item303 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 304.
#[derive(Debug, Clone, Default)]
pub struct Item304 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item304 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 305.
#[derive(Debug, Clone, Default)]
pub struct Item305 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item305 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 306.
#[derive(Debug, Clone, Default)]
pub struct Item306 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item306 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 307.
#[derive(Debug, Clone, Default)]
pub struct Item307 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item307 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 308.
#[derive(Debug, Clone, Default)]
pub struct Item308 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item308 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 309.
#[derive(Debug, Clone, Default)]
pub struct Item309 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item309 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 310.
#[derive(Debug, Clone, Default)]
pub struct Item310 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item310 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 311.
#[derive(Debug, Clone, Default)]
pub struct Item311 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item311 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 312.
#[derive(Debug, Clone, Default)]
pub struct Item312 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item312 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 313.
#[derive(Debug, Clone, Default)]
pub struct Item313 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item313 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 314.
#[derive(Debug, Clone, Default)]
pub struct Item314 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item314 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 315.
#[derive(Debug, Clone, Default)]
pub struct Item315 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item315 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 316.
#[derive(Debug, Clone, Default)]
pub struct Item316 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item316 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 317.
#[derive(Debug, Clone, Default)]
pub struct Item317 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item317 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 318.
#[derive(Debug, Clone, Default)]
pub struct Item318 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item318 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 319.
#[derive(Debug, Clone, Default)]
pub struct Item319 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item319 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 320.
#[derive(Debug, Clone, Default)]
pub struct Item320 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item320 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 321.
#[derive(Debug, Clone, Default)]
pub struct Item321 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item321 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 322.
#[derive(Debug, Clone, Default)]
pub struct Item322 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item322 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 323.
#[derive(Debug, Clone, Default)]
pub struct Item323 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item323 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 324.
#[derive(Debug, Clone, Default)]
pub struct Item324 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item324 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 325.
#[derive(Debug, Clone, Default)]
pub struct Item325 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item325 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 326.
#[derive(Debug, Clone, Default)]
pub struct Item326 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item326 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 327.
#[derive(Debug, Clone, Default)]
pub struct Item327 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item327 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 328.
#[derive(Debug, Clone, Default)]
pub struct Item328 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item328 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 329.
#[derive(Debug, Clone, Default)]
pub struct Item329 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item329 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 330.
#[derive(Debug, Clone, Default)]
pub struct Item330 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item330 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 331.
#[derive(Debug, Clone, Default)]
pub struct Item331 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item331 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 332.
#[derive(Debug, Clone, Default)]
pub struct Item332 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item332 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 333.
#[derive(Debug, Clone, Default)]
pub struct Item333 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item333 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 334.
#[derive(Debug, Clone, Default)]
pub struct Item334 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item334 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 335.
#[derive(Debug, Clone, Default)]
pub struct Item335 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item335 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 336.
#[derive(Debug, Clone, Default)]
pub struct Item336 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item336 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 337.
#[derive(Debug, Clone, Default)]
pub struct Item337 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item337 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 338.
#[derive(Debug, Clone, Default)]
pub struct Item338 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item338 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 339.
#[derive(Debug, Clone, Default)]
pub struct Item339 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item339 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 340.
#[derive(Debug, Clone, Default)]
pub struct Item340 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item340 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 341.
#[derive(Debug, Clone, Default)]
pub struct Item341 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item341 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 342.
#[derive(Debug, Clone, Default)]
pub struct Item342 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item342 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 343.
#[derive(Debug, Clone, Default)]
pub struct Item343 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item343 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 344.
#[derive(Debug, Clone, Default)]
pub struct Item344 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item344 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 345.
#[derive(Debug, Clone, Default)]
pub struct Item345 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item345 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 346.
#[derive(Debug, Clone, Default)]
pub struct Item346 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item346 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 347.
#[derive(Debug, Clone, Default)]
pub struct Item347 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item347 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 348.
#[derive(Debug, Clone, Default)]
pub struct Item348 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item348 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 349.
#[derive(Debug, Clone, Default)]
pub struct Item349 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item349 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 350.
#[derive(Debug, Clone, Default)]
pub struct Item350 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item350 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 351.
#[derive(Debug, Clone, Default)]
pub struct Item351 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item351 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 352.
#[derive(Debug, Clone, Default)]
pub struct Item352 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item352 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 353.
#[derive(Debug, Clone, Default)]
pub struct Item353 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item353 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 354.
#[derive(Debug, Clone, Default)]
pub struct Item354 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item354 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 355.
#[derive(Debug, Clone, Default)]
pub struct Item355 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item355 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 356.
#[derive(Debug, Clone, Default)]
pub struct Item356 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item356 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 357.
#[derive(Debug, Clone, Default)]
pub struct Item357 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item357 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 358.
#[derive(Debug, Clone, Default)]
pub struct Item358 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item358 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 359.
#[derive(Debug, Clone, Default)]
pub struct Item359 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item359 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 360.
#[derive(Debug, Clone, Default)]
pub struct Item360 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item360 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 361.
#[derive(Debug, Clone, Default)]
pub struct Item361 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item361 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 362.
#[derive(Debug, Clone, Default)]
pub struct Item362 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item362 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 363.
#[derive(Debug, Clone, Default)]
pub struct Item363 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item363 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 364.
#[derive(Debug, Clone, Default)]
pub struct Item364 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item364 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 365.
#[derive(Debug, Clone, Default)]
pub struct Item365 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item365 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 366.
#[derive(Debug, Clone, Default)]
pub struct Item366 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item366 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 367.
#[derive(Debug, Clone, Default)]
pub struct Item367 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item367 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 368.
#[derive(Debug, Clone, Default)]
pub struct Item368 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item368 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 369.
#[derive(Debug, Clone, Default)]
pub struct Item369 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item369 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 370.
#[derive(Debug, Clone, Default)]
pub struct Item370 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item370 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 371.
#[derive(Debug, Clone, Default)]
pub struct Item371 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item371 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 372.
#[derive(Debug, Clone, Default)]
pub struct Item372 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item372 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 373.
#[derive(Debug, Clone, Default)]
pub struct Item373 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item373 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 374.
#[derive(Debug, Clone, Default)]
pub struct Item374 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item374 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 375.
#[derive(Debug, Clone, Default)]
pub struct Item375 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item375 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 376.
#[derive(Debug, Clone, Default)]
pub struct Item376 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item376 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 377.
#[derive(Debug, Clone, Default)]
pub struct Item377 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item377 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 378.
#[derive(Debug, Clone, Default)]
pub struct Item378 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item378 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 379.
#[derive(Debug, Clone, Default)]
pub struct Item379 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item379 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 380.
#[derive(Debug, Clone, Default)]
pub struct Item380 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item380 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 381.
#[derive(Debug, Clone, Default)]
pub struct Item381 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item381 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 382.
#[derive(Debug, Clone, Default)]
pub struct Item382 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item382 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 383.
#[derive(Debug, Clone, Default)]
pub struct Item383 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item383 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 384.
#[derive(Debug, Clone, Default)]
pub struct Item384 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item384 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 385.
#[derive(Debug, Clone, Default)]
pub struct Item385 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item385 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 386.
#[derive(Debug, Clone, Default)]
pub struct Item386 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item386 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 387.
#[derive(Debug, Clone, Default)]
pub struct Item387 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item387 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 388.
#[derive(Debug, Clone, Default)]
pub struct Item388 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item388 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 389.
#[derive(Debug, Clone, Default)]
pub struct Item389 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item389 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 390.
#[derive(Debug, Clone, Default)]
pub struct Item390 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item390 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 391.
#[derive(Debug, Clone, Default)]
pub struct Item391 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item391 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 392.
#[derive(Debug, Clone, Default)]
pub struct Item392 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item392 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 393.
#[derive(Debug, Clone, Default)]
pub struct Item393 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item393 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 394.
#[derive(Debug, Clone, Default)]
pub struct Item394 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item394 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 395.
#[derive(Debug, Clone, Default)]
pub struct Item395 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item395 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 396.
#[derive(Debug, Clone, Default)]
pub struct Item396 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item396 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 397.
#[derive(Debug, Clone, Default)]
pub struct Item397 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item397 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 398.
#[derive(Debug, Clone, Default)]
pub struct Item398 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item398 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 399.
#[derive(Debug, Clone, Default)]
pub struct Item399 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item399 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 400.
#[derive(Debug, Clone, Default)]
pub struct Item400 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item400 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 401.
#[derive(Debug, Clone, Default)]
pub struct Item401 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item401 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 402.
#[derive(Debug, Clone, Default)]
pub struct Item402 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item402 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 403.
#[derive(Debug, Clone, Default)]
pub struct Item403 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item403 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 404.
#[derive(Debug, Clone, Default)]
pub struct Item404 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item404 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 405.
#[derive(Debug, Clone, Default)]
pub struct Item405 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item405 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 406.
#[derive(Debug, Clone, Default)]
pub struct Item406 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item406 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 407.
#[derive(Debug, Clone, Default)]
pub struct Item407 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item407 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 408.
#[derive(Debug, Clone, Default)]
pub struct Item408 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item408 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 409.
#[derive(Debug, Clone, Default)]
pub struct Item409 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item409 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 410.
#[derive(Debug, Clone, Default)]
pub struct Item410 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item410 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 411.
#[derive(Debug, Clone, Default)]
pub struct Item411 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item411 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 412.
#[derive(Debug, Clone, Default)]
pub struct Item412 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item412 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 413.
#[derive(Debug, Clone, Default)]
pub struct Item413 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item413 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 414.
#[derive(Debug, Clone, Default)]
pub struct Item414 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item414 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 415.
#[derive(Debug, Clone, Default)]
pub struct Item415 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item415 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 416.
#[derive(Debug, Clone, Default)]
pub struct Item416 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item416 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 417.
#[derive(Debug, Clone, Default)]
pub struct Item417 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item417 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 418.
#[derive(Debug, Clone, Default)]
pub struct Item418 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item418 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 419.
#[derive(Debug, Clone, Default)]
pub struct Item419 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item419 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 420.
#[derive(Debug, Clone, Default)]
pub struct Item420 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item420 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 421.
#[derive(Debug, Clone, Default)]
pub struct Item421 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item421 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 422.
#[derive(Debug, Clone, Default)]
pub struct Item422 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item422 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 423.
#[derive(Debug, Clone, Default)]
pub struct Item423 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item423 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 424.
#[derive(Debug, Clone, Default)]
pub struct Item424 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item424 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 425.
#[derive(Debug, Clone, Default)]
pub struct Item425 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item425 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 426.
#[derive(Debug, Clone, Default)]
pub struct Item426 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item426 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 427.
#[derive(Debug, Clone, Default)]
pub struct Item427 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item427 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 428.
#[derive(Debug, Clone, Default)]
pub struct Item428 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item428 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 429.
#[derive(Debug, Clone, Default)]
pub struct Item429 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item429 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 430.
#[derive(Debug, Clone, Default)]
pub struct Item430 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item430 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 431.
#[derive(Debug, Clone, Default)]
pub struct Item431 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item431 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 432.
#[derive(Debug, Clone, Default)]
pub struct Item432 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item432 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 433.
#[derive(Debug, Clone, Default)]
pub struct Item433 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item433 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 434.
#[derive(Debug, Clone, Default)]
pub struct Item434 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item434 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 435.
#[derive(Debug, Clone, Default)]
pub struct Item435 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item435 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 436.
#[derive(Debug, Clone, Default)]
pub struct Item436 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item436 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 437.
#[derive(Debug, Clone, Default)]
pub struct Item437 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item437 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 438.
#[derive(Debug, Clone, Default)]
pub struct Item438 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item438 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 439.
#[derive(Debug, Clone, Default)]
pub struct Item439 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item439 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 440.
#[derive(Debug, Clone, Default)]
pub struct Item440 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item440 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 441.
#[derive(Debug, Clone, Default)]
pub struct Item441 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item441 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 442.
#[derive(Debug, Clone, Default)]
pub struct Item442 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item442 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 443.
#[derive(Debug, Clone, Default)]
pub struct Item443 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item443 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 444.
#[derive(Debug, Clone, Default)]
pub struct Item444 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item444 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 445.
#[derive(Debug, Clone, Default)]
pub struct Item445 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item445 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 446.
#[derive(Debug, Clone, Default)]
pub struct Item446 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item446 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 447.
#[derive(Debug, Clone, Default)]
pub struct Item447 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item447 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 448.
#[derive(Debug, Clone, Default)]
pub struct Item448 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item448 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 449.
#[derive(Debug, Clone, Default)]
pub struct Item449 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item449 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 450.
#[derive(Debug, Clone, Default)]
pub struct Item450 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item450 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 451.
#[derive(Debug, Clone, Default)]
pub struct Item451 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item451 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 452.
#[derive(Debug, Clone, Default)]
pub struct Item452 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item452 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

/// Struct nomor 453.
#[derive(Debug, Clone, Default)]
pub struct Item453 {
    pub id: u64,
    pub name: String,
    pub values: Vec<(u32, Option<String>)>,
}

impl Item453 {
    pub fn total(&self) -> u64 {
        let mut sum = 0u64;
        for (value, label) in &self.values {
            if let Some(label) = label.as_deref() {
                sum += label.len() as u64 * u64::from(*value);
            } else {
                sum = sum.wrapping_add(0x1F);
            }
        }
        format!("{}-{}", self.id, self.name).len() as u64 + sum
    }
}

// padding 9990
// padding 9991
// padding 9992
// padding 9993
// padding 9994
// padding 9995
// padding 9996
// padding 9997

pub fn main() {}
