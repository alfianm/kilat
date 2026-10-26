//! Lokasi folder config.

use std::path::{Path, PathBuf};

use crate::ConfigError;

pub const SETTINGS_FILE: &str = "settings.toml";
pub const KEYMAP_FILE: &str = "keymap.toml";
pub const DRAFTS_DIR: &str = "drafts";

/// Folder config Kilat beserta path file di dalamnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigDir {
    root: PathBuf,
}

impl ConfigDir {
    /// `KILAT_CONFIG_DIR` kalau di-set, selain itu
    /// `~/Library/Application Support/Kilat`.
    pub fn from_env() -> Result<Self, ConfigError> {
        if let Some(dir) = std::env::var_os("KILAT_CONFIG_DIR") {
            return Ok(Self::new(PathBuf::from(dir)));
        }
        let base = directories::BaseDirs::new().ok_or(ConfigError::NoHome)?;
        Ok(Self::new(
            base.home_dir()
                .join("Library")
                .join("Application Support")
                .join("Kilat"),
        ))
    }

    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn settings_path(&self) -> PathBuf {
        self.root.join(SETTINGS_FILE)
    }

    pub fn keymap_path(&self) -> PathBuf {
        self.root.join(KEYMAP_FILE)
    }

    pub fn drafts_path(&self) -> PathBuf {
        self.root.join(DRAFTS_DIR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_inside_root() {
        let dir = ConfigDir::new("/tmp/kilat-cfg");
        assert_eq!(
            dir.settings_path(),
            PathBuf::from("/tmp/kilat-cfg/settings.toml")
        );
        assert_eq!(
            dir.keymap_path(),
            PathBuf::from("/tmp/kilat-cfg/keymap.toml")
        );
        assert_eq!(dir.drafts_path(), PathBuf::from("/tmp/kilat-cfg/drafts"));
    }
}
