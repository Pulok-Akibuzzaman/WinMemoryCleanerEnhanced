//! Low-level NT / Win32 FFI bindings not exposed directly by the `windows` crate.

use std::ffi::c_void;

pub const SYSTEM_FILE_CACHE_INFORMATION: i32 = 21;
pub const SYSTEM_MEMORY_LIST_INFORMATION: i32 = 80;
pub const SYSTEM_COMBINE_PHYSICAL_MEMORY_INFORMATION: i32 = 130;
pub const SYSTEM_REGISTRY_RECONCILIATION_INFORMATION: i32 = 155;

pub const MEMORY_EMPTY_WORKING_SETS: i32 = 2;
pub const MEMORY_FLUSH_MODIFIED_LIST: i32 = 3;
pub const MEMORY_PURGE_STANDBY_LIST: i32 = 4;
pub const MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST: i32 = 5;

pub const FSCTL_DISCARD_VOLUME_CACHE: u32 = 0x0009_0054;
pub const FSCTL_RESET_WRITE_ORDER: u32 = 0x0009_00F8;

#[repr(C)]
#[derive(Debug, Default)]
pub struct MemoryCombineInformationEx {
    pub handle: usize,
    pub pages_combined: usize,
    pub flags: u64,
}

#[repr(C)]
#[derive(Debug, Default)]
pub struct SystemFileCacheInformation {
    pub current_size: usize,
    pub peak_size: usize,
    pub page_fault_count: u32,
    pub minimum_working_set: usize,
    pub maximum_working_set: usize,
    pub current_size_including_transition_in_pages: usize,
    pub peak_size_including_transition_in_pages: usize,
    pub transition_repurpose_count: u32,
    pub flags: u32,
}

#[link(name = "ntdll")]
unsafe extern "system" {
    pub fn NtSetSystemInformation(
        system_information_class: i32,
        system_information: *mut c_void,
        system_information_length: u32,
    ) -> i32;

    pub fn RtlNtStatusToDosError(status: i32) -> u32;
}

/// Convert an NTSTATUS code into a readable Win32 error message.
pub fn ntstatus_to_error(status: i32) -> std::io::Error {
    // SAFETY: `RtlNtStatusToDosError` is a pure status-code mapping function in ntdll.
    let win32_err = unsafe { RtlNtStatusToDosError(status) };
    std::io::Error::from_raw_os_error(win32_err as i32)
}
