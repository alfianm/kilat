//! `settings.toml`.

use serde::{Deserialize, Serialize};

use crate::{ConfigDir, Loaded, SCHEMA_VERSION, load::load_or_create};

/// Isi default `settings.toml` yang ditulis saat file belum ada.
pub const DEFAULT_SETTINGS_TOML: &str = r##"# Settings Kilat. Hapus file ini untuk kembali ke default.
schema_version = 1

[editor]
# Dipakai kalau terpasang; kalau tidak, jatuh ke "Menlo".
font_family = "JetBrains Mono"
font_size = 14.0
line_height = 1.5
tab_size = 4
insert_spaces = true
soft_wrap = false

[theme]
name = "kilat-dark"
bracket_colors = ["#FFD700", "#DA70D6", "#179FFF"]

[files]
respect_gitignore = true
# File lebih besar dari ini dibuka read-only tanpa highlighting.
max_highlight_bytes = 5_000_000
autosave_draft_secs = 5
"##;

pub const DEFAULT_FONT_FAMILY: &str = "JetBrains Mono";
pub const FALLBACK_FONT_FAMILY: &str = "Menlo";
pub const DEFAULT_BRACKET_COLORS: [&str; 3] = ["#FFD700", "#DA70D6", "#179FFF"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub schema_version: u32,
    pub editor: EditorSettings,
    pub theme: ThemeSettings,
    pub files: FileSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EditorSettings {
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub tab_size: u32,
    pub insert_spaces: bool,
    pub soft_wrap: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeSettings {
    pub name: String,
    pub bracket_colors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FileSettings {
    pub respect_gitignore: bool,
    pub max_highlight_bytes: u64,
    pub autosave_draft_secs: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            editor: EditorSettings::default(),
            theme: ThemeSettings::default(),
            files: FileSettings::default(),
        }
    }
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            font_family: DEFAULT_FONT_FAMILY.to_string(),
            font_size: 14.0,
            line_height: 1.5,
            tab_size: 4,
            insert_spaces: true,
            soft_wrap: false,
        }
    }
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            name: "kilat-dark".to_string(),
            bracket_colors: DEFAULT_BRACKET_COLORS.map(String::from).to_vec(),
        }
    }
}

impl Default for FileSettings {
    fn default() -> Self {
        Self {
            respect_gitignore: true,
            max_highlight_bytes: 5_000_000,
            autosave_draft_secs: 5,
        }
    }
}

impl Settings {
    /// Muat `settings.toml` dari `dir`; lihat [`crate::LoadStatus`].
    pub fn load(dir: &ConfigDir) -> Loaded<Self> {
        load_or_create(&dir.settings_path(), DEFAULT_SETTINGS_TOML, Self::validate)
    }

    /// Clamp nilai di luar rentang wajar; kembalikan peringatan per field.
    pub fn validate(&mut self) -> Vec<String> {
        let mut warnings = Vec::new();
        let editor = &mut self.editor;

        clamp_f32(
            &mut editor.font_size,
            6.0,
            72.0,
            "editor.font_size",
            &mut warnings,
        );
        clamp_f32(
            &mut editor.line_height,
            1.0,
            3.0,
            "editor.line_height",
            &mut warnings,
        );
        if !(1..=16).contains(&editor.tab_size) {
            warnings.push(format!(
                "editor.tab_size {} di luar 1..=16, memakai 4",
                editor.tab_size
            ));
            editor.tab_size = 4;
        }
        if editor.font_family.trim().is_empty() {
            warnings.push("editor.font_family kosong, memakai default".to_string());
            editor.font_family = DEFAULT_FONT_FAMILY.to_string();
        }
        if self.theme.name.trim().is_empty() {
            warnings.push("theme.name kosong, memakai kilat-dark".to_string());
            self.theme.name = ThemeSettings::default().name;
        }
        if self.theme.bracket_colors.len() < 2
            || !self.theme.bracket_colors.iter().all(|c| is_hex_color(c))
        {
            warnings.push(format!(
                "theme.bracket_colors {:?} tidak valid (butuh >= 2 warna #RRGGBB), memakai default",
                self.theme.bracket_colors
            ));
            self.theme.bracket_colors = ThemeSettings::default().bracket_colors;
        }
        if self.files.autosave_draft_secs == 0 {
            warnings.push("files.autosave_draft_secs 0, memakai 5".to_string());
            self.files.autosave_draft_secs = 5;
        }
        self.schema_version = SCHEMA_VERSION;
        warnings
    }
}

fn clamp_f32(value: &mut f32, min: f32, max: f32, name: &str, warnings: &mut Vec<String>) {
    if !value.is_finite() || *value < min || *value > max {
        let clamped = if value.is_finite() {
            value.clamp(min, max)
        } else {
            min
        };
        warnings.push(format!(
            "{name} {value} di luar {min}..={max}, memakai {clamped}"
        ));
        *value = clamped;
    }
}

/// `#RGB`, `#RRGGBB`, atau `#RRGGBBAA`.
pub fn is_hex_color(text: &str) -> bool {
    let Some(hex) = text.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 3 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::LoadStatus;

    fn temp_dir() -> (tempfile::TempDir, ConfigDir) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = ConfigDir::new(tmp.path().join("Kilat"));
        (tmp, dir)
    }

    #[test]
    fn missing_file_is_created_from_default() {
        let (_tmp, dir) = temp_dir();
        let loaded = Settings::load(&dir);
        assert_eq!(loaded.status, LoadStatus::Created);
        assert_eq!(loaded.value, Settings::default());
        assert_eq!(loaded.value.editor.font_size, 14.0);
        let written = fs::read_to_string(dir.settings_path()).unwrap();
        assert_eq!(written, DEFAULT_SETTINGS_TOML);

        // Dimuat ulang: sekarang file ada dan valid, hasilnya sama dengan default.
        let again = Settings::load(&dir);
        assert_eq!(again.status, LoadStatus::Loaded);
        assert_eq!(again.value, Settings::default());
        assert!(again.warnings.is_empty());
    }

    #[test]
    fn existing_file_keeps_its_font_size() {
        let (_tmp, dir) = temp_dir();
        fs::create_dir_all(dir.root()).unwrap();
        let existing = DEFAULT_SETTINGS_TOML.replace("font_size = 14.0", "font_size = 13.0");
        assert_ne!(existing, DEFAULT_SETTINGS_TOML);
        fs::write(dir.settings_path(), &existing).unwrap();
        assert_eq!(Settings::load(&dir).value.editor.font_size, 13.0);
        assert_eq!(fs::read_to_string(dir.settings_path()).unwrap(), existing);
    }

    #[test]
    fn valid_file_is_loaded_with_partial_fields() {
        let (_tmp, dir) = temp_dir();
        fs::create_dir_all(dir.root()).unwrap();
        fs::write(
            dir.settings_path(),
            "schema_version = 1\n[editor]\nfont_size = 15.5\ntab_size = 2\n[files]\nrespect_gitignore = false\n",
        )
        .unwrap();
        let loaded = Settings::load(&dir);
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.value.editor.font_size, 15.5);
        assert_eq!(loaded.value.editor.tab_size, 2);
        assert!(!loaded.value.files.respect_gitignore);
        assert_eq!(loaded.value.editor.font_family, DEFAULT_FONT_FAMILY);
        assert_eq!(loaded.value.theme, ThemeSettings::default());
    }

    #[test]
    fn broken_file_falls_back_to_default_and_is_untouched() {
        let (_tmp, dir) = temp_dir();
        fs::create_dir_all(dir.root()).unwrap();
        let broken = "[editor\nfont_size = = 3";
        fs::write(dir.settings_path(), broken).unwrap();
        let loaded = Settings::load(&dir);
        match &loaded.status {
            LoadStatus::Invalid(message) => {
                assert!(message.contains("settings.toml"), "pesan: {message}");
            }
            other => panic!("status salah: {other:?}"),
        }
        assert_eq!(loaded.value, Settings::default());
        assert_eq!(fs::read_to_string(dir.settings_path()).unwrap(), broken);
    }

    #[test]
    fn wrong_types_and_unknown_fields_are_invalid() {
        let (_tmp, dir) = temp_dir();
        fs::create_dir_all(dir.root()).unwrap();
        fs::write(dir.settings_path(), "[editor]\nfont_size = \"besar\"\n").unwrap();
        assert!(matches!(
            Settings::load(&dir).status,
            LoadStatus::Invalid(_)
        ));

        fs::write(dir.settings_path(), "[editor]\nfont_sise = 12\n").unwrap();
        assert!(matches!(
            Settings::load(&dir).status,
            LoadStatus::Invalid(_)
        ));
    }

    #[test]
    fn newer_schema_is_rejected() {
        let (_tmp, dir) = temp_dir();
        fs::create_dir_all(dir.root()).unwrap();
        fs::write(dir.settings_path(), "schema_version = 99\n").unwrap();
        let loaded = Settings::load(&dir);
        assert!(matches!(loaded.status, LoadStatus::Invalid(ref m) if m.contains("99")));
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let mut settings = Settings::default();
        settings.editor.font_size = 400.0;
        settings.editor.tab_size = 0;
        settings.editor.line_height = f32::NAN;
        settings.theme.bracket_colors = vec!["merah".into()];
        let warnings = settings.validate();
        assert_eq!(warnings.len(), 4, "{warnings:?}");
        assert_eq!(settings.editor.font_size, 72.0);
        assert_eq!(settings.editor.tab_size, 4);
        assert_eq!(settings.editor.line_height, 1.0);
        assert_eq!(settings.theme, ThemeSettings::default());
    }

    #[test]
    fn hex_colors() {
        assert!(is_hex_color("#FFD700"));
        assert!(is_hex_color("#fff"));
        assert!(is_hex_color("#179FFFAA"));
        assert!(!is_hex_color("FFD700"));
        assert!(!is_hex_color("#GGGGGG"));
        assert!(!is_hex_color("#12345"));
    }

    #[test]
    fn default_template_matches_default_struct() {
        let parsed: Settings = toml::from_str(DEFAULT_SETTINGS_TOML).unwrap();
        assert_eq!(parsed, Settings::default());
    }
}
