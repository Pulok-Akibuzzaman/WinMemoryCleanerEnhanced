use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ThemePalette {
    pub accent: String,
    pub memory_bar_indicator_background: String,
    pub memory_bar_track_background: String,
    pub primary_background: String,
    pub primary_border: String,
    pub secondary_background: String,
    pub secondary_border: String,
    pub secondary_disabled: String,
    pub secondary_foreground: String,
}

const DARK_THEME_JSON: &str = include_str!("../../../src/Resources/Themes/DarkTheme.json");
const LIGHT_THEME_JSON: &str = include_str!("../../../src/Resources/Themes/LightTheme.json");

impl ThemePalette {
    pub fn load(mode: ThemeMode) -> Self {
        let json = match mode {
            ThemeMode::Dark => DARK_THEME_JSON,
            ThemeMode::Light => LIGHT_THEME_JSON,
        }
        .trim_start_matches('\u{feff}');
        serde_json::from_str(json).unwrap_or_else(|_| Self {
            accent: "#00AEF7".into(),
            memory_bar_indicator_background: "#E0360A".into(),
            memory_bar_track_background: "#00AA41".into(),
            primary_background: "#202020".into(),
            primary_border: "#303030".into(),
            secondary_background: "#2C2C2C".into(),
            secondary_border: "#707070".into(),
            secondary_disabled: "#999999".into(),
            secondary_foreground: "#FFFFFF".into(),
        })
    }
}

/// Parse a `#RRGGBB` hex string into `0xRRGGBB` `u32`.
pub fn parse_hex_rgb(hex: &str) -> u32 {
    let trimmed = hex.trim().trim_start_matches('#');
    u32::from_str_radix(trimmed, 16).unwrap_or(0x202020)
}
