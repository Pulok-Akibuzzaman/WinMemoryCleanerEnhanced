use bitflags::bitflags;
use serde::{Deserialize, Serialize};
use std::fmt;

bitflags! {
    /// Windows memory areas that can be optimized.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct MemoryAreas: u32 {
        const NONE                      = 0;
        const COMBINED_PAGE_LIST        = 1 << 0;
        const MODIFIED_FILE_CACHE       = 1 << 1;
        const MODIFIED_PAGE_LIST        = 1 << 2;
        const REGISTRY_CACHE            = 1 << 3;
        const STANDBY_LIST              = 1 << 4;
        const STANDBY_LIST_LOW_PRIORITY = 1 << 5;
        const SYSTEM_FILE_CACHE         = 1 << 6;
        const WORKING_SET               = 1 << 7;
    }
}

impl Default for MemoryAreas {
    fn default() -> Self {
        Self::COMBINED_PAGE_LIST
            | Self::MODIFIED_FILE_CACHE
            | Self::MODIFIED_PAGE_LIST
            | Self::REGISTRY_CACHE
            | Self::STANDBY_LIST
            | Self::SYSTEM_FILE_CACHE
            | Self::WORKING_SET
    }
}

impl MemoryAreas {
    /// Returns all individual memory area flags in display order.
    pub const ALL_AREAS: &'static [(Self, &'static str)] = &[
        (Self::COMBINED_PAGE_LIST, "CombinedPageList"),
        (Self::MODIFIED_FILE_CACHE, "ModifiedFileCache"),
        (Self::MODIFIED_PAGE_LIST, "ModifiedPageList"),
        (Self::REGISTRY_CACHE, "RegistryCache"),
        (Self::STANDBY_LIST, "StandbyList"),
        (Self::STANDBY_LIST_LOW_PRIORITY, "StandbyListLowPriority"),
        (Self::SYSTEM_FILE_CACHE, "SystemFileCache"),
        (Self::WORKING_SET, "WorkingSet"),
    ];
}

/// Reason why an optimization was triggered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptimizationReason {
    LowMemory,
    Manual,
    Schedule,
}

impl OptimizationReason {
    pub const fn localization_key(self) -> &'static str {
        match self {
            Self::LowMemory => "LowMemory",
            Self::Manual => "Manual",
            Self::Schedule => "Schedule",
        }
    }
}

/// Human-readable byte formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryUnit {
    B,
    KB,
    MB,
    GB,
    TB,
}

impl fmt::Display for MemoryUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::B => write!(f, "B"),
            Self::KB => write!(f, "KB"),
            Self::MB => write!(f, "MB"),
            Self::GB => write!(f, "GB"),
            Self::TB => write!(f, "TB"),
        }
    }
}

/// Format a byte count into `(value, unit)` with base-1024 units.
pub fn format_bytes(bytes: u64) -> (f64, MemoryUnit) {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;

    let b = bytes as f64;
    if b >= TB {
        (b / TB, MemoryUnit::TB)
    } else if b >= GB {
        (b / GB, MemoryUnit::GB)
    } else if b >= MB {
        (b / MB, MemoryUnit::MB)
    } else if b >= KB {
        (b / KB, MemoryUnit::KB)
    } else {
        (b, MemoryUnit::B)
    }
}

/// Format a byte count as a compact string like `"12.34 GB"`.
pub fn format_bytes_string(bytes: u64) -> String {
    let (val, unit) = format_bytes(bytes);
    match unit {
        MemoryUnit::B => format!("{bytes} B"),
        _ => format!("{val:.2} {unit}"),
    }
}

/// Snapshot of a single memory pool (physical or virtual).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoryStats {
    pub total: u64,
    pub free: u64,
    pub used: u64,
}

impl MemoryStats {
    pub fn from_total_free(total: u64, free: u64) -> Self {
        let used = total.saturating_sub(free);
        Self { total, free, used }
    }

    /// Percentage of memory used (`0.0..=100.0`).
    pub fn used_percent(self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            ((self.used as f64 / self.total as f64) * 100.0) as f32
        }
    }

    /// Percentage of memory free (`0.0..=100.0`).
    pub fn free_percent(self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            ((self.free as f64 / self.total as f64) * 100.0) as f32
        }
    }
}

/// Physical and virtual memory snapshot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoryInfo {
    pub physical: MemoryStats,
    pub virtual_mem: MemoryStats,
}

/// Per-area outcome of an optimization pass.
#[derive(Debug, Clone)]
pub struct AreaOptimizationResult {
    pub area: MemoryAreas,
    pub name_key: &'static str,
    pub duration_ms: u64,
    pub error: Option<String>,
}

/// Summary of a full optimization run.
#[derive(Debug, Clone)]
pub struct OptimizationReport {
    pub reason: OptimizationReason,
    pub before: MemoryInfo,
    pub after: MemoryInfo,
    pub freed_physical_bytes: i64,
    pub duration_ms: u64,
    pub areas: Vec<AreaOptimizationResult>,
}
