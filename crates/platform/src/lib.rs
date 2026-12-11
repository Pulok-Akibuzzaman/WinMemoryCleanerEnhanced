//! Windows native memory optimization, privileges, and service integration.

pub mod memory;
pub mod ntapi;
pub mod service;
pub mod system;

pub use memory::{enable_privilege, optimize_memory, query_memory_info};
pub use service::run_windows_service;
pub use system::{
    SingleInstanceGuard, acquire_single_instance, is_elevated, set_process_priority,
    set_run_on_startup, set_window_always_on_top, set_window_not_topmost,
    trim_own_working_set,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_memory_info_returns_nonzero_physical_ram() {
        let info = query_memory_info().expect("GlobalMemoryStatusEx should succeed");
        assert!(info.physical.total > 0);
        assert!(info.physical.free <= info.physical.total);
    }
}
