use anyhow::{Context, Result};
use std::mem::size_of;
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, HANDLE};
use windows::Win32::UI::WindowsAndMessaging::{HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegDeleteValueW, RegOpenKeyExW,
    RegSetValueExW,
};
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, HIGH_PRIORITY_CLASS, IDLE_PRIORITY_CLASS,
    NORMAL_PRIORITY_CLASS, OpenProcessToken, SetPriorityClass,
};
use windows::core::PCWSTR;
use wmc_core::{APP_NAME, Priority};

const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const MUTEX_NAME: &str = "Local\\WinMemoryCleanerEnhanced_Rust_SingleInstance";

/// Guard that releases the single-instance mutex on drop.
pub struct SingleInstanceGuard {
    handle: HANDLE,
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: `self.handle` was created by `CreateMutexW`.
            let _ = unsafe { CloseHandle(self.handle) };
        }
    }
}

/// Try to acquire the single-instance mutex. Returns `None` if another instance is running.
pub fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    let wide: Vec<u16> = MUTEX_NAME.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `wide` is null-terminated UTF-16.
    let handle = unsafe { CreateMutexW(None, true, PCWSTR(wide.as_ptr())) }.ok()?;
    // SAFETY: `GetLastError` checks whether the mutex already existed.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        let _ = unsafe { CloseHandle(handle) };
        return None;
    }
    Some(SingleInstanceGuard { handle })
}

/// Returns `true` if the current process is running with administrator privileges.
pub fn is_elevated() -> bool {
    let mut token = HANDLE::default();
    // SAFETY: `GetCurrentProcess` returns a pseudo-handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }
    let mut elevation = TOKEN_ELEVATION::default();
    let mut ret_len = 0u32;
    // SAFETY: `token` is valid and `elevation` buffer matches `TOKEN_ELEVATION`.
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
    }
    .is_ok();
    let _ = unsafe { CloseHandle(token) };
    ok && elevation.TokenIsElevated != 0
}

/// Set the Windows scheduling priority for the current process.
pub fn set_process_priority(priority: Priority) {
    let class = match priority {
        Priority::Low => IDLE_PRIORITY_CLASS,
        Priority::Normal => NORMAL_PRIORITY_CLASS,
        Priority::High => HIGH_PRIORITY_CLASS,
    };
    // SAFETY: `GetCurrentProcess()` is always valid for `SetPriorityClass`.
    let _ = unsafe { SetPriorityClass(GetCurrentProcess(), class) };
}

/// Set or clear the native Windows topmost flag for a GPUI window.
pub fn set_window_always_on_top(window: &gpui::Window) -> Result<()> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("Unable to obtain native window handle: {error}"))?;
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        anyhow::bail!("The native window handle is not a Win32 handle")
    };

    let hwnd = HWND(win32.hwnd.get() as *mut std::ffi::c_void);
    // SAFETY: `hwnd` comes from GPUI's raw window handle and remains valid for this call.
    unsafe { SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) }
        .context("SetWindowPos(HWND_TOPMOST) failed")
}

/// Clear the native Windows topmost flag for a GPUI window.
pub fn set_window_not_topmost(window: &gpui::Window) -> Result<()> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("Unable to obtain native window handle: {error}"))?;
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        anyhow::bail!("The native window handle is not a Win32 handle")
    };

    let hwnd = HWND(win32.hwnd.get() as *mut std::ffi::c_void);
    // SAFETY: `hwnd` comes from GPUI's raw window handle and remains valid for this call.
    unsafe { SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) }
        .context("SetWindowPos(HWND_NOTOPMOST) failed")
}

/// Trim the cleaner's own working set (used when minimizing/closing to tray).
pub fn trim_own_working_set() {
    // SAFETY: `GetCurrentProcess()` is a valid pseudo-handle for `EmptyWorkingSet`.
    let _ = unsafe { EmptyWorkingSet(GetCurrentProcess()) };
}

/// Configure `HKCU\...\Run` to launch this executable on Windows startup.
pub fn set_run_on_startup(enabled: bool) -> Result<()> {
    let subkey: Vec<u16> = RUN_KEY_PATH
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let value_name: Vec<u16> = APP_NAME.encode_utf16().chain(std::iter::once(0)).collect();

    let mut hkey = windows::Win32::System::Registry::HKEY::default();
    // SAFETY: Opening HKCU Run key with `KEY_SET_VALUE`.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status.0 != 0 {
        anyhow::bail!("RegOpenKeyExW failed with status {}", status.0);
    }

    let result = if enabled {
        let exe = std::env::current_exe().context("Failed to locate current executable")?;
        let quoted = format!("\"{}\" --silent", exe.display());
        let data: Vec<u16> = quoted.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `data` is a null-terminated UTF-16 `REG_SZ` string; byte length is `data.len() * 2`.
        let byte_slice = unsafe {
            std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 2)
        };
        let st = unsafe {
            RegSetValueExW(
                hkey,
                PCWSTR(value_name.as_ptr()),
                Some(0),
                REG_SZ,
                Some(byte_slice),
            )
        };
        if st.0 != 0 {
            Err(anyhow::anyhow!("RegSetValueExW failed with status {}", st.0))
        } else {
            Ok(())
        }
    } else {
        // SAFETY: Deleting value from HKCU Run key; ignore not-found errors.
        let _ = unsafe { RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr())) };
        Ok(())
    };

    // SAFETY: `hkey` was opened by `RegOpenKeyExW`.
    let _ = unsafe { RegCloseKey(hkey) };
    result
}
