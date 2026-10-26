//! `kilat-theme`: format tema TOML Kilat dan tema bawaan "Kilat Dark".
//!
//! Tema berisi warna UI (background, foreground, selection, cursor, ...),
//! satu warna per scope token (lihat `kilat_syntax::Scope`), dan warna kurung
//! bergilir untuk bracket pair colorization.

mod vscode;

use std::{collections::BTreeMap, fmt, str::FromStr};

use kilat_syntax::Scope;
use serde::Deserialize;

pub use vscode::import_vscode;

/// Tema bawaan: `(nama, isi TOML)`.
pub const BUILTIN_THEMES: &[(&str, &str)] =
    &[("kilat-dark", include_str!("../themes/kilat-dark.toml"))];

pub const DEFAULT_THEME: &str = "kilat-dark";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ThemeError {
    #[error("tema `{0}` tidak dikenal")]
    Unknown(String),
    #[error("tema tidak valid: {0}")]
    Parse(String),
    #[error("warna `{value}` untuk {field} tidak valid (format #RRGGBB atau #RRGGBBAA)")]
    Color { field: String, value: String },
    #[error("scope `{0}` tidak dikenal di [syntax]")]
    UnknownScope(String),
}

/// Warna RGBA 8-bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    /// `0xRRGGBBAA`.
    pub fn to_u32(self) -> u32 {
        u32::from_be_bytes([self.r, self.g, self.b, self.a])
    }
}

impl FromStr for Rgba {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let hex = text.trim().strip_prefix('#').ok_or(())?;
        let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2).ok_or(())?, 16).map_err(|_| ());
        let nibble = |i: usize| {
            let v = u8::from_str_radix(hex.get(i..i + 1).ok_or(())?, 16).map_err(|_| ())?;
            Ok::<u8, ()>(v * 17)
        };
        match hex.len() {
            3 => Ok(Self {
                r: nibble(0)?,
                g: nibble(1)?,
                b: nibble(2)?,
                a: 255,
            }),
            6 => Ok(Self {
                r: byte(0)?,
                g: byte(2)?,
                b: byte(4)?,
                a: 255,
            }),
            8 => Ok(Self {
                r: byte(0)?,
                g: byte(2)?,
                b: byte(4)?,
                a: byte(6)?,
            }),
            _ => Err(()),
        }
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.a == 255 {
            write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            write!(
                f,
                "#{:02X}{:02X}{:02X}{:02X}",
                self.r, self.g, self.b, self.a
            )
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Dark,
    Light,
}

/// Warna UI editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiColors {
    pub background: Rgba,
    pub foreground: Rgba,
    pub selection: Rgba,
    pub cursor: Rgba,
    pub line_highlight: Rgba,
    pub gutter: Rgba,
    pub gutter_active: Rgba,
    pub sidebar: Rgba,
    pub border: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub error: Rgba,
    pub warning: Rgba,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub name: String,
    pub appearance: Appearance,
    pub colors: UiColors,
    /// Scope tanpa warna jatuh ke `colors.foreground`.
    pub syntax: BTreeMap<Scope, Rgba>,
    /// Warna kurung bergilir: `brackets[depth % len]`.
    pub brackets: Vec<Rgba>,
    pub unmatched_bracket: Rgba,
}

impl Theme {
    /// Warna untuk `scope`, dengan fallback ke foreground.
    pub fn color(&self, scope: Scope) -> Rgba {
        self.syntax
            .get(&scope)
            .copied()
            .unwrap_or(self.colors.foreground)
    }

    /// Warna kurung untuk kedalaman `depth` (0-based).
    pub fn bracket_color(&self, depth: usize) -> Rgba {
        if self.brackets.is_empty() {
            return self.colors.foreground;
        }
        self.brackets[depth % self.brackets.len()]
    }

    /// Tema bawaan berdasarkan nama.
    pub fn builtin(name: &str) -> Result<Self, ThemeError> {
        let (_, source) = BUILTIN_THEMES
            .iter()
            .find(|(builtin, _)| *builtin == name)
            .ok_or_else(|| ThemeError::Unknown(name.to_string()))?;
        Self::parse(source)
    }

    /// Parse tema dari TOML.
    pub fn parse(source: &str) -> Result<Self, ThemeError> {
        let file: ThemeFile =
            toml::from_str(source).map_err(|err| ThemeError::Parse(err.to_string()))?;
        file.resolve()
    }

    /// Ganti warna kurung (dari `settings.toml` `theme.bracket_colors`).
    pub fn with_bracket_colors(mut self, colors: &[String]) -> Result<Self, ThemeError> {
        let parsed = colors
            .iter()
            .map(|value| color("brackets.colors", value))
            .collect::<Result<Vec<_>, _>>()?;
        if !parsed.is_empty() {
            self.brackets = parsed;
        }
        Ok(self)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    name: String,
    #[serde(default = "default_appearance")]
    appearance: String,
    colors: ColorsFile,
    #[serde(default)]
    syntax: BTreeMap<String, String>,
    #[serde(default)]
    brackets: BracketsFile,
}

fn default_appearance() -> String {
    "dark".to_string()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorsFile {
    background: String,
    foreground: String,
    selection: String,
    cursor: String,
    line_highlight: Option<String>,
    gutter: Option<String>,
    gutter_active: Option<String>,
    sidebar: Option<String>,
    border: Option<String>,
    muted: Option<String>,
    accent: Option<String>,
    error: Option<String>,
    warning: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct BracketsFile {
    #[serde(default)]
    colors: Vec<String>,
    unmatched: Option<String>,
}

fn color(field: &str, value: &str) -> Result<Rgba, ThemeError> {
    value.parse().map_err(|_| ThemeError::Color {
        field: field.to_string(),
        value: value.to_string(),
    })
}

fn optional(field: &str, value: Option<&String>, fallback: Rgba) -> Result<Rgba, ThemeError> {
    value.map_or(Ok(fallback), |value| color(field, value))
}

impl ThemeFile {
    fn resolve(self) -> Result<Theme, ThemeError> {
        let appearance = match self.appearance.as_str() {
            "dark" => Appearance::Dark,
            "light" => Appearance::Light,
            other => {
                return Err(ThemeError::Parse(format!(
                    "appearance `{other}` (harus dark atau light)"
                )));
            }
        };
        let c = &self.colors;
        let background = color("colors.background", &c.background)?;
        let foreground = color("colors.foreground", &c.foreground)?;
        let colors = UiColors {
            background,
            foreground,
            selection: color("colors.selection", &c.selection)?,
            cursor: color("colors.cursor", &c.cursor)?,
            line_highlight: optional(
                "colors.line_highlight",
                c.line_highlight.as_ref(),
                background,
            )?,
            gutter: optional("colors.gutter", c.gutter.as_ref(), foreground)?,
            gutter_active: optional("colors.gutter_active", c.gutter_active.as_ref(), foreground)?,
            sidebar: optional("colors.sidebar", c.sidebar.as_ref(), background)?,
            border: optional("colors.border", c.border.as_ref(), background)?,
            muted: optional("colors.muted", c.muted.as_ref(), foreground)?,
            accent: optional("colors.accent", c.accent.as_ref(), foreground)?,
            error: optional("colors.error", c.error.as_ref(), foreground)?,
            warning: optional("colors.warning", c.warning.as_ref(), foreground)?,
        };

        let mut syntax = BTreeMap::new();
        for (name, value) in &self.syntax {
            let scope = Scope::ALL
                .into_iter()
                .find(|scope| scope.name() == name)
                .ok_or_else(|| ThemeError::UnknownScope(name.clone()))?;
            syntax.insert(scope, color(&format!("syntax.{name}"), value)?);
        }

        let brackets = self
            .brackets
            .colors
            .iter()
            .map(|value| color("brackets.colors", value))
            .collect::<Result<Vec<_>, _>>()?;
        let unmatched_bracket = optional(
            "brackets.unmatched",
            self.brackets.unmatched.as_ref(),
            colors.error,
        )?;

        Ok(Theme {
            name: self.name,
            appearance,
            colors,
            syntax,
            brackets,
            unmatched_bracket,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_kilat_dark_is_complete() {
        let theme = Theme::builtin(DEFAULT_THEME).unwrap();
        assert_eq!(theme.name, "kilat-dark");
        assert_eq!(theme.appearance, Appearance::Dark);
        for scope in Scope::ALL {
            assert!(
                theme.syntax.contains_key(&scope),
                "scope {scope:?} tanpa warna"
            );
        }
        let brackets: Vec<String> = theme.brackets.iter().map(ToString::to_string).collect();
        assert_eq!(brackets, ["#FFD700", "#DA70D6", "#179FFF"]);
        assert_eq!(theme.bracket_color(0).to_string(), "#FFD700");
        assert_eq!(theme.bracket_color(4).to_string(), "#DA70D6");
        assert_eq!(theme.colors.background.to_string(), "#282C34");
    }

    #[test]
    fn colors_parse() {
        assert_eq!(
            "#fff".parse::<Rgba>(),
            Ok(Rgba {
                r: 255,
                g: 255,
                b: 255,
                a: 255
            })
        );
        assert_eq!(
            "#11223344".parse::<Rgba>().map(Rgba::to_u32),
            Ok(0x1122_3344)
        );
        assert!("123456".parse::<Rgba>().is_err());
        assert!("#12345".parse::<Rgba>().is_err());
        assert!("#GG0000".parse::<Rgba>().is_err());
    }

    #[test]
    fn minimal_theme_uses_fallbacks() {
        let theme = Theme::parse(
            "name = \"x\"\n[colors]\nbackground = \"#000000\"\nforeground = \"#FFFFFF\"\nselection = \"#333333\"\ncursor = \"#FF0000\"\n",
        )
        .unwrap();
        assert_eq!(theme.color(Scope::Keyword).to_string(), "#FFFFFF");
        assert_eq!(theme.bracket_color(3).to_string(), "#FFFFFF");
        assert_eq!(theme.colors.sidebar.to_string(), "#000000");
    }

    #[test]
    fn invalid_themes_are_rejected() {
        assert_eq!(
            Theme::builtin("tidak-ada"),
            Err(ThemeError::Unknown("tidak-ada".into()))
        );
        let base = "name = \"x\"\n[colors]\nbackground = \"#000000\"\nforeground = \"#FFFFFF\"\nselection = \"#333333\"\ncursor = \"#FF0000\"\n";
        assert!(matches!(
            Theme::parse(&format!("{base}[syntax]\nkeyword = \"ungu\"\n")),
            Err(ThemeError::Color { .. })
        ));
        assert!(matches!(
            Theme::parse(&format!("{base}[syntax]\nterbang = \"#FFFFFF\"\n")),
            Err(ThemeError::UnknownScope(_))
        ));
        assert!(matches!(
            Theme::parse("name = 1"),
            Err(ThemeError::Parse(_))
        ));
    }

    #[test]
    fn bracket_override_from_settings() {
        let theme = Theme::builtin(DEFAULT_THEME)
            .unwrap()
            .with_bracket_colors(&["#010203".into(), "#040506".into()])
            .unwrap();
        assert_eq!(theme.bracket_color(1).to_string(), "#040506");
        assert!(
            Theme::builtin(DEFAULT_THEME)
                .unwrap()
                .with_bracket_colors(&["x".into()])
                .is_err()
        );
    }
}
