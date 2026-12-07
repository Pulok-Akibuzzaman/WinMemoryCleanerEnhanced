use crate::ntapi::{
    FSCTL_DISCARD_VOLUME_CACHE, FSCTL_RESET_WRITE_ORDER, MEMORY_EMPTY_WORKING_SETS,
    MEMORY_FLUSH_MODIFIED_LIST, MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST, MEMORY_PURGE_STANDBY_LIST,
    MemoryCombineInformationEx, NtSetSystemInformation, SYSTEM_COMBINE_PHYSICAL_MEMORY_INFORMATION,
    SYSTEM_FILE_CACHE_INFORMATION, SYSTEM_MEMORY_LIST_INFORMATION,
    SYSTEM_REGISTRY_RECONCILIATION_INFORMATION, SystemFileCacheInformation, ntstatus_to_error,
};
use anyhow::{Context, Result};
use std::ffi::c_void;
use std::mem::size_of;
use std::time::Instant;
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, GetLastError, HANDLE, LUID};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_NO_BUFFERING, FILE_SHARE_READ, FILE_SHARE_WRITE, FlushFileBuffers,
    GetDriveTypeW, GetLogicalDrives, OPEN_EXISTING,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Memory::SetSystemFileCacheSize;
use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
};
use windows::core::PCWSTR;
use wmc_core::{
    AreaOptimizationResult, MemoryAreas, MemoryInfo, MemoryStats, OptimizationReason,
    OptimizationReport, Settings,
};

const SE_DEBUG_NAME: &str = "SeDebugPrivilege";
const SE_INCREASE_QUOTA_NAME: &str = "SeIncreaseQuotaPrivilege";
const SE_PROFILE_SINGLE_PROCESS_NAME: &str = "SeProfileSingleProcessPrivilege";

// DriveType constants from WinBase.h
const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;

/// Query current physical and virtual memory statistics via `GlobalMemoryStatusEx`.
pub fn query_memory_info() -> Result<MemoryInfo> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is properly initialized with `dwLength` set to its struct size.
    unsafe { GlobalMemoryStatusEx(&mut status) }.context("GlobalMemoryStatusEx failed")?;

    Ok(MemoryInfo {
        physical: MemoryStats::from_total_free(status.ullTotalPhys, status.ullAvailPhys),
        virtual_mem: MemoryStats::from_total_free(
            status.ullTotalPageFile,
            status.ullAvailPageFile,
        ),
    })
}

/// Enable a Windows privilege on the current process token.
pub fn enable_privilege(privilege_name: &str) -> Result<()> {
    let mut token = HANDLE::default();
    // SAFETY: `GetCurrentProcess()` returns a pseudo-handle; `token` is an out-pointer.
    unsafe {
        OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        )
    }
    .context("OpenProcessToken failed")?;

    let result = (|| -> Result<()> {
        let wide: Vec<u16> = privilege_name
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut luid = LUID::default();
        // SAFETY: `wide` is null-terminated UTF-16.
        unsafe { LookupPrivilegeValueW(PCWSTR::null(), PCWSTR(wide.as_ptr()), &mut luid) }
            .with_context(|| format!("LookupPrivilegeValueW({privilege_name}) failed"))?;

        let mut tp = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            ..Default::default()
        };
        tp.Privileges[0].Luid = luid;
        tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;

        // SAFETY: `token` is a valid process token handle and `tp` is initialized.
        unsafe { AdjustTokenPrivileges(token, false, Some(&tp), 0, None, None) }
            .with_context(|| format!("AdjustTokenPrivileges({privilege_name}) failed"))?;

        // SAFETY: `GetLastError` reads the calling thread's last-error code.
        let err = unsafe { GetLastError() };
        if err != ERROR_SUCCESS {
            anyhow::bail!("Privilege {privilege_name} not assigned (Win32 error {})", err.0);
        }
        Ok(())
    })();

    // SAFETY: `token` was opened by `OpenProcessToken`.
    let _ = unsafe { CloseHandle(token) };
    result
}

/// Run all selected memory optimization passes and return a detailed report.
pub fn optimize_memory<F>(
    areas: MemoryAreas,
    reason: OptimizationReason,
    settings: &Settings,
    mut on_progress: F,
) -> OptimizationReport
where
    F: FnMut(u8, &str),
{
    let start = Instant::now();
    let before = query_memory_info().unwrap_or_default();

    // Best-effort privilege elevation
    let _ = enable_privilege(SE_DEBUG_NAME);
    let _ = enable_privilege(SE_INCREASE_QUOTA_NAME);
    let _ = enable_privilege(SE_PROFILE_SINGLE_PROCESS_NAME);

    let selected: Vec<(MemoryAreas, &'static str)> = MemoryAreas::ALL_AREAS
        .iter()
        .copied()
        .filter(|(flag, _)| areas.contains(*flag))
        .collect();

    let total = selected.len().max(1);
    let mut results = Vec::with_capacity(selected.len());

    for (idx, (flag, name_key)) in selected.into_iter().enumerate() {
        let pct = (((idx + 1) * 100) / total) as u8;
        on_progress(pct, name_key);

        let area_start = Instant::now();
        let outcome = match flag {
            MemoryAreas::COMBINED_PAGE_LIST => optimize_combined_page_list(),
            MemoryAreas::MODIFIED_FILE_CACHE => optimize_modified_file_cache(),
            MemoryAreas::MODIFIED_PAGE_LIST => {
                call_memory_list_command(MEMORY_FLUSH_MODIFIED_LIST)
            }
            MemoryAreas::REGISTRY_CACHE => optimize_registry_cache(),
            MemoryAreas::STANDBY_LIST => call_memory_list_command(MEMORY_PURGE_STANDBY_LIST),
            MemoryAreas::STANDBY_LIST_LOW_PRIORITY => {
                call_memory_list_command(MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST)
            }
            MemoryAreas::SYSTEM_FILE_CACHE => optimize_system_file_cache(),
            MemoryAreas::WORKING_SET => optimize_working_set(settings),
            _ => Ok(()),
        };

        results.push(AreaOptimizationResult {
            area: flag,
            name_key,
            duration_ms: area_start.elapsed().as_millis() as u64,
            error: outcome.err().map(|e| e.to_string()),
        });
    }

    let after = query_memory_info().unwrap_or_default();
    let freed_physical_bytes = after.physical.free as i64 - before.physical.free as i64;

    OptimizationReport {
        reason,
        before,
        after,
        freed_physical_bytes,
        duration_ms: start.elapsed().as_millis() as u64,
        areas: results,
    }
}

fn call_memory_list_command(mut command: i32) -> Result<()> {
    // SAFETY: `command` is a valid 4-byte `SYSTEM_MEMORY_LIST_COMMAND` value.
    let status = unsafe {
        NtSetSystemInformation(
            SYSTEM_MEMORY_LIST_INFORMATION,
            (&raw mut command).cast::<c_void>(),
            size_of::<i32>() as u32,
        )
    };
    if status != 0 {
        return Err(ntstatus_to_error(status).into());
    }
    Ok(())
}

fn optimize_combined_page_list() -> Result<()> {
    let mut info = MemoryCombineInformationEx::default();
    // SAFETY: `info` is a valid `MEMORY_COMBINE_INFORMATION_EX` buffer.
    let status = unsafe {
        NtSetSystemInformation(
            SYSTEM_COMBINE_PHYSICAL_MEMORY_INFORMATION,
            (&raw mut info).cast::<c_void>(),
            size_of::<MemoryCombineInformationEx>() as u32,
        )
    };
    if status != 0 {
        return Err(ntstatus_to_error(status).into());
    }
    Ok(())
}

fn optimize_registry_cache() -> Result<()> {
    // SAFETY: `SystemRegistryReconciliationInformation` takes null/0.
    let status = unsafe {
        NtSetSystemInformation(
            SYSTEM_REGISTRY_RECONCILIATION_INFORMATION,
            std::ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return Err(ntstatus_to_error(status).into());
    }
    Ok(())
}

fn optimize_system_file_cache() -> Result<()> {
    let mut info = SystemFileCacheInformation {
        minimum_working_set: usize::MAX,
        maximum_working_set: usize::MAX,
        ..Default::default()
    };
    // SAFETY: `info` is a valid `SYSTEM_FILECACHE_INFORMATION` struct.
    let status = unsafe {
        NtSetSystemInformation(
            SYSTEM_FILE_CACHE_INFORMATION,
            (&raw mut info).cast::<c_void>(),
            size_of::<SystemFileCacheInformation>() as u32,
        )
    };
    if status != 0 {
        return Err(ntstatus_to_error(status).into());
    }

    // SAFETY: Passing `usize::MAX` for both min and max flushes the system file cache.
    let _ = unsafe { SetSystemFileCacheSize(usize::MAX, usize::MAX, 0) };
    Ok(())
}

fn optimize_modified_file_cache() -> Result<()> {
    // SAFETY: `GetLogicalDrives` returns a bitmask of mounted drive letters.
    let mask = unsafe { GetLogicalDrives() };
    for idx in 0..26u32 {
        if (mask & (1 << idx)) == 0 {
            continue;
        }
        let letter = (b'A' + idx as u8) as char;
        let root: Vec<u16> = format!("{letter}:\\\0").encode_utf16().collect();
        // SAFETY: `root` is null-terminated UTF-16.
        let drive_type = unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) };
        if drive_type != DRIVE_FIXED && drive_type != DRIVE_REMOVABLE {
            continue;
        }

        let volume: Vec<u16> = format!("\\\\.\\{letter}:\0").encode_utf16().collect();
        // SAFETY: `volume` is a null-terminated volume path.
        let handle = unsafe {
            CreateFileW(
                PCWSTR(volume.as_ptr()),
                0x8000_0000 | 0x4000_0000, // GENERIC_READ | GENERIC_WRITE
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_NO_BUFFERING,
                None,
            )
        };
        if let Ok(h) = handle {
            // SAFETY: `h` is a valid volume handle.
            unsafe {
                let _ = FlushFileBuffers(h);
                let mut bytes_returned = 0u32;
                let _ = DeviceIoControl(
                    h,
                    FSCTL_DISCARD_VOLUME_CACHE,
                    None,
                    0,
                    None,
                    0,
                    Some(&mut bytes_returned),
                    None,
                );
                let _ = DeviceIoControl(
                    h,
                    FSCTL_RESET_WRITE_ORDER,
                    None,
                    0,
                    None,
                    0,
                    Some(&mut bytes_returned),
                    None,
                );
                let _ = CloseHandle(h);
            }
        }
    }
    Ok(())
}

fn optimize_working_set(settings: &Settings) -> Result<()> {
    // SAFETY: `GetCurrentProcessId` returns the current PID.
    let self_pid = unsafe { GetCurrentProcessId() };

    // SAFETY: `TH32CS_SNAPPROCESS` takes a snapshot of running processes.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
        .context("CreateToolhelp32Snapshot failed")?;

    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    // SAFETY: `snapshot` is valid and `entry.dwSize` is initialized.
    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
        loop {
            if entry.th32ProcessID != 0 && entry.th32ProcessID != self_pid {
                let name_len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe_name = String::from_utf16_lossy(&entry.szExeFile[..name_len]);

                if !settings.is_process_excluded(&exe_name) {
                    // SAFETY: Opening process with minimal required rights for `EmptyWorkingSet`.
                    if let Ok(proc_handle) = unsafe {
                        OpenProcess(
                            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                            false,
                            entry.th32ProcessID,
                        )
                    } {
                        // SAFETY: `proc_handle` is a valid process handle.
                        let _ = unsafe { EmptyWorkingSet(proc_handle) };
                        let _ = unsafe { CloseHandle(proc_handle) };
                    }
                }
            }

            // SAFETY: Advancing snapshot iterator.
            if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                break;
            }
        }
    }

    // SAFETY: `snapshot` was created by `CreateToolhelp32Snapshot`.
    let _ = unsafe { CloseHandle(snapshot) };

    // Also invoke system-wide working set empty if no exclusions block it
    if settings.process_exclusion_list.is_empty() {
        let _ = call_memory_list_command(MEMORY_EMPTY_WORKING_SETS);
    }

    Ok(())
}
