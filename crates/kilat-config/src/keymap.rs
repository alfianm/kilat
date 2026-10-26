//! `keymap.toml`: override keybinding per aksi di atas default VS Code macOS
//! (PRD Lampiran A).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ConfigDir, LoadStatus, Loaded, SCHEMA_VERSION, load::load_or_create};

/// Default keybinding: `(nama aksi, keystroke GPUI)`. Option+klik (tambah
/// kursor) adalah gesture mouse, jadi tidak ada di sini.
pub const DEFAULT_BINDINGS: &[(&str, &str)] = &[
    ("quick_open", "cmd-p"),
    ("find", "cmd-f"),
    ("replace", "cmd-alt-f"),
    ("find_in_project", "cmd-shift-f"),
    ("toggle_sidebar", "cmd-b"),
    ("new_file", "cmd-n"),
    ("open_folder", "cmd-o"),
    ("save", "cmd-s"),
    ("save_all", "cmd-alt-s"),
    ("close_tab", "cmd-w"),
    ("reopen_closed_tab", "cmd-shift-t"),
    ("next_tab", "cmd-alt-right"),
    ("previous_tab", "cmd-alt-left"),
    ("go_to_line", "cmd-g"),
    ("select_next_occurrence", "cmd-d"),
    ("toggle_line_comment", "cmd-/"),
    ("duplicate_line", "cmd-shift-d"),
    ("move_line_up", "alt-up"),
    ("move_line_down", "alt-down"),
    ("toggle_soft_wrap", "alt-z"),
    ("undo", "cmd-z"),
    ("redo", "cmd-shift-z"),
    ("zoom_in", "cmd-="),
    ("zoom_out", "cmd--"),
    ("zoom_reset", "cmd-0"),
    ("open_settings", "cmd-,"),
    ("quit", "cmd-q"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub action: String,
    /// Keystroke format GPUI (`cmd-shift-p`). `None` berarti dinonaktifkan user.
    pub keystroke: Option<String>,
}

/// Keybinding final setelah override user diterapkan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap {
    bindings: Vec<Binding>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct KeymapFile {
    schema_version: u32,
    bindings: BTreeMap<String, String>,
}

impl Default for Keymap {
    fn default() -> Self {
        Self {
            bindings: DEFAULT_BINDINGS
                .iter()
                .map(|(action, key)| Binding {
                    action: (*action).to_string(),
                    keystroke: Some((*key).to_string()),
                })
                .collect(),
        }
    }
}

impl Keymap {
    /// Muat `keymap.toml` dari `dir`. File yang belum ada dibuat berisi daftar
    /// default dalam komentar.
    pub fn load(dir: &ConfigDir) -> Loaded<Self> {
        let template = default_keymap_toml();
        let loaded = load_or_create::<KeymapFile>(&dir.keymap_path(), &template, |file| {
            let mut warnings = Vec::new();
            file.bindings.retain(|action, _| {
                let known = DEFAULT_BINDINGS.iter().any(|(name, _)| name == action);
                if !known {
                    warnings.push(format!("aksi tidak dikenal `{action}`, diabaikan"));
                }
                known
            });
            warnings
        });

        let value = match loaded.status {
            LoadStatus::Invalid(_) => Keymap::default(),
            _ => Keymap::default().with_overrides(&loaded.value.bindings),
        };
        Loaded {
            value,
            status: loaded.status,
            warnings: loaded.warnings,
        }
    }

    fn with_overrides(mut self, overrides: &BTreeMap<String, String>) -> Self {
        for binding in &mut self.bindings {
            if let Some(key) = overrides.get(&binding.action) {
                let key = key.trim();
                binding.keystroke = (!key.is_empty()).then(|| key.to_string());
            }
        }
        self
    }

    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    /// Keystroke aktif untuk `action`, kalau ada.
    pub fn keystroke(&self, action: &str) -> Option<&str> {
        self.bindings
            .iter()
            .find(|binding| binding.action == action)
            .and_then(|binding| binding.keystroke.as_deref())
    }
}

/// Template `keymap.toml`: semua default ditulis sebagai komentar supaya user
/// tinggal membuka komentar dan mengganti tombolnya.
pub fn default_keymap_toml() -> String {
    let mut text = String::from(
        "# Keymap Kilat. Format: nama_aksi = \"keystroke\" (contoh \"cmd-shift-p\").\n\
         # String kosong menonaktifkan aksi. Baris yang dikomentari = default.\n",
    );
    text.push_str(&format!(
        "schema_version = {SCHEMA_VERSION}\n\n[bindings]\n"
    ));
    for (action, key) in DEFAULT_BINDINGS {
        text.push_str(&format!("# {action} = \"{key}\"\n"));
    }
    text
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn temp_dir() -> (tempfile::TempDir, ConfigDir) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = ConfigDir::new(tmp.path());
        (tmp, dir)
    }

    #[test]
    fn missing_keymap_is_created() {
        let (_tmp, dir) = temp_dir();
        let loaded = Keymap::load(&dir);
        assert_eq!(loaded.status, LoadStatus::Created);
        assert_eq!(loaded.value, Keymap::default());
        let text = fs::read_to_string(dir.keymap_path()).unwrap();
        assert!(text.contains("# quick_open = \"cmd-p\""));
        // Template harus bisa dibaca ulang tanpa peringatan.
        let again = Keymap::load(&dir);
        assert_eq!(again.status, LoadStatus::Loaded);
        assert_eq!(again.value, Keymap::default());
    }

    #[test]
    fn overrides_apply_and_unknown_actions_warn() {
        let (_tmp, dir) = temp_dir();
        fs::write(
            dir.keymap_path(),
            "[bindings]\nquick_open = \"cmd-shift-o\"\ngo_to_line = \"\"\nterbang = \"cmd-j\"\n",
        )
        .unwrap();
        let loaded = Keymap::load(&dir);
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.value.keystroke("quick_open"), Some("cmd-shift-o"));
        assert_eq!(loaded.value.keystroke("go_to_line"), None);
        assert_eq!(loaded.value.keystroke("save"), Some("cmd-s"));
        assert_eq!(loaded.warnings.len(), 1);
        assert!(loaded.warnings[0].contains("terbang"));
    }

    #[test]
    fn broken_keymap_uses_defaults() {
        let (_tmp, dir) = temp_dir();
        fs::write(dir.keymap_path(), "[bindings\n").unwrap();
        let loaded = Keymap::load(&dir);
        assert!(matches!(loaded.status, LoadStatus::Invalid(_)));
        assert_eq!(loaded.value, Keymap::default());
    }

    #[test]
    fn defaults_cover_prd_table() {
        let keymap = Keymap::default();
        assert_eq!(keymap.bindings().len(), DEFAULT_BINDINGS.len());
        assert_eq!(keymap.keystroke("find_in_project"), Some("cmd-shift-f"));
        assert_eq!(keymap.keystroke("reopen_closed_tab"), Some("cmd-shift-t"));
        let mut names: Vec<_> = DEFAULT_BINDINGS.iter().map(|(a, _)| *a).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), DEFAULT_BINDINGS.len(), "nama aksi duplikat");
    }
}
