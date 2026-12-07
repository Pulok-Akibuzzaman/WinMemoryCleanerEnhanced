//! Core domain types, settings, themes, and localization for WinMemoryCleanerEnhanced.

pub mod i18n;
pub mod memory;
pub mod settings;
pub mod theme;

pub use i18n::{LANGUAGES, Localizer};
pub use memory::{
    AreaOptimizationResult, MemoryAreas, MemoryInfo, MemoryStats, MemoryUnit, OptimizationReason,
    OptimizationReport, format_bytes, format_bytes_string,
};
pub use settings::{APP_NAME, APP_TITLE, APP_VERSION, Priority, Settings};
pub use theme::{ThemeMode, ThemePalette, parse_hex_rgb};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_stats_percent_calculations() {
        let stats = MemoryStats::from_total_free(16 * 1024 * 1024 * 1024, 4 * 1024 * 1024 * 1024);
        assert_eq!(stats.used, 12 * 1024 * 1024 * 1024);
        assert!((stats.used_percent() - 75.0).abs() < 0.01);
        assert!((stats.free_percent() - 25.0).abs() < 0.01);
    }

    #[test]
    fn format_bytes_human_readable() {
        assert_eq!(format_bytes_string(512), "512 B");
        assert_eq!(format_bytes_string(1024), "1.00 KB");
        assert_eq!(format_bytes_string(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn process_exclusion_case_insensitive() {
        let mut settings = Settings::default();
        settings.process_exclusion_list.insert("chrome.exe".into());
        assert!(settings.is_process_excluded("Chrome.exe"));
        assert!(settings.is_process_excluded("CHROME"));
        assert!(!settings.is_process_excluded("notepad.exe"));
    }

    #[test]
    fn localizer_loads_and_falls_back() {
        let loc = Localizer::new("en");
        assert_eq!(loc.get("Optimize"), "optimize");
        assert_eq!(loc.get("NonExistentKey"), "NonExistentKey");

        let ja = Localizer::new("ja");
        assert_ne!(ja.get("Optimize"), "Optimize");
    }

    #[test]
    fn theme_palette_loads_dark_and_light() {
        let dark = ThemePalette::load(ThemeMode::Dark);
        assert_eq!(parse_hex_rgb(&dark.primary_background), 0x202020);
        let light = ThemePalette::load(ThemeMode::Light);
        assert_eq!(parse_hex_rgb(&light.primary_background), 0xFFFFFF);
    }
}
