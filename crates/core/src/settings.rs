use crate::memory::MemoryAreas;
use crate::theme::ThemeMode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

pub const APP_NAME: &str = "WinMemoryCleanerEnhanced";
pub const APP_TITLE: &str = "Windows Memory Cleaner Enhanced";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Priority {
    #[default]
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub always_on_top: bool,
    /// Auto-optimization interval in minutes (`0` = disabled).
    pub auto_optimization_interval_mins: u32,
    /// Trigger auto-optimization when free physical memory falls below this percentage (`0` = disabled).
    pub auto_optimization_memory_usage_pct: u8,
    pub close_after_optimization: bool,
    pub close_to_tray: bool,
    pub compact_mode: bool,
    pub font_size: f32,
    pub language: String,
    pub memory_areas: MemoryAreas,
    pub hotkey_enabled: bool,
    pub hotkey_modifiers: u32,
    pub hotkey_key: String,
    pub process_exclusion_list: BTreeSet<String>,
    pub priority: Priority,
    pub run_on_startup: bool,
    pub show_optimization_notifications: bool,
    pub show_virtual_memory: bool,
    pub start_minimized: bool,
    pub theme: ThemeMode,
    pub tray_show_memory_usage: bool,
    pub tray_optimize_on_middle_click: bool,
    pub tray_warning_level: u8,
    pub tray_danger_level: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            always_on_top: false,
            auto_optimization_interval_mins: 0,
            auto_optimization_memory_usage_pct: 0,
            close_after_optimization: false,
            close_to_tray: true,
            compact_mode: false,
            font_size: 13.0,
            language: "en".to_string(),
            memory_areas: MemoryAreas::default(),
            hotkey_enabled: true,
            hotkey_modifiers: 0x0002 | 0x0004, // Ctrl + Shift
            hotkey_key: "M".to_string(),
            process_exclusion_list: BTreeSet::new(),
            priority: Priority::Low,
            run_on_startup: false,
            show_optimization_notifications: true,
            show_virtual_memory: false,
            start_minimized: false,
            theme: ThemeMode::Dark,
            tray_show_memory_usage: true,
            tray_optimize_on_middle_click: true,
            tray_warning_level: 75,
            tray_danger_level: 90,
        }
    }
}

impl Settings {
    /// Returns `%APPDATA%\WinMemoryCleanerEnhanced\settings.json` (or local fallback).
    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join(APP_NAME).join("settings.json")
    }

    /// Load settings from disk, falling back to defaults if missing or invalid.
    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// Persist settings to disk.
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        fs::write(path, json)
    }

    /// Check if a process name (case-insensitive, with or without `.exe`) is excluded.
    pub fn is_process_excluded(&self, process_name: &str) -> bool {
        let normalized = process_name
            .trim()
            .strip_suffix(".exe")
            .or_else(|| process_name.trim().strip_suffix(".EXE"))
            .unwrap_or(process_name.trim());
        self.process_exclusion_list.iter().any(|entry| {
            let entry_norm = entry
                .trim()
                .strip_suffix(".exe")
                .or_else(|| entry.trim().strip_suffix(".EXE"))
                .unwrap_or(entry.trim());
            entry_norm.eq_ignore_ascii_case(normalized)
        })
    }
}
