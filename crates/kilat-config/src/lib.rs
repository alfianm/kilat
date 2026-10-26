//! `kilat-config`: `settings.toml`, `keymap.toml`, dan lokasi folder config.
//!
//! Semua file tinggal di `~/Library/Application Support/Kilat/` (bisa dipindah
//! dengan env `KILAT_CONFIG_DIR`). Loader tidak pernah gagal total: file yang
//! tidak ada dibuat dari default, file rusak dilaporkan lewat [`LoadStatus`] dan
//! log, lalu app jalan dengan default.

pub mod drafts;
pub mod fsutil;
pub mod keymap;
mod load;
pub mod paths;
pub mod settings;

pub use drafts::DraftStore;
pub use keymap::{Binding, Keymap};
pub use load::{ConfigError, LoadStatus, Loaded};
pub use paths::ConfigDir;
pub use settings::Settings;

/// Versi skema yang ditulis oleh build ini ke `settings.toml` dan `keymap.toml`.
pub const SCHEMA_VERSION: u32 = 1;
