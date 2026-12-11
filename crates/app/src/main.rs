#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::{Arc, Mutex, OnceLock};
use windows::core::{PCWSTR, w};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, HBRUSH, WHITE_BRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use wmc_core::{APP_TITLE, MemoryAreas, OptimizationReason, Settings, format_bytes_string};
use wmc_platform::{acquire_single_instance, optimize_memory, query_memory_info, trim_own_working_set};

const ID_OPTIMIZE: i32 = 1001;
const ID_STARTUP: i32 = 1002;
const ID_CLOSE_AFTER: i32 = 1003;
const ID_THEME: i32 = 1004;
const ID_COMPACT: i32 = 1005;
const ID_AREA_BASE: i32 = 1100;
const STATUS_TIMER: usize = 1;
const STATUS_ID: i32 = 2001;
const MEMORY_TIMER_MS: u32 = 1000;

static STATE: OnceLock<Arc<Mutex<AppState>>> = OnceLock::new();

#[derive(Clone)]
struct AppState {
    settings: Settings,
    status: String,
}

fn state() -> &'static Arc<Mutex<AppState>> {
    STATE.get().expect("state initialized")
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn checked(control: HWND) -> bool {
    unsafe { SendMessageW(control, BM_GETCHECK, None, None).0 == BST_CHECKED.0 as isize }
}

fn set_checked(control: HWND, value: bool) {
    unsafe {
        let _ = SendMessageW(control, BM_SETCHECK, Some(WPARAM(if value { BST_CHECKED.0 as usize } else { 0 })), None);
    }
}

fn dlg_item(hwnd: HWND, id: i32) -> Option<HWND> {
    unsafe { GetDlgItem(Some(hwnd), id).ok() }
}

fn update_status(hwnd: HWND) {
    let status = state().lock().unwrap().status.clone();
    let status = wide(&status);
    if let Some(control) = dlg_item(hwnd, STATUS_ID) {
        unsafe { let _ = SetWindowTextW(control, PCWSTR(status.as_ptr())); }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let hinst = unsafe { GetModuleHandleW(None).unwrap_or_default() };
            unsafe {
                let title = wide(APP_TITLE);
                let _ = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("STATIC"), PCWSTR(title.as_ptr()),
                    WS_CHILD | WS_VISIBLE, 16, 12, 550, 24, Some(hwnd), None, Some(hinst.into()), None);

                let status = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("STATIC"), w!("Ready"),
                    WS_CHILD | WS_VISIBLE, 16, 40, 550, 22, Some(hwnd), Some(HMENU(STATUS_ID as *mut std::ffi::c_void)), Some(hinst.into()), None);

                let info = query_memory_info().unwrap_or_default();
                let phys = format!("Physical RAM: {:.1}% used — {} used / {} total",
                    info.physical.used_percent(), format_bytes_string(info.physical.used), format_bytes_string(info.physical.total));
                let phys = wide(&phys);
                let _ = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("STATIC"), PCWSTR(phys.as_ptr()),
                    WS_CHILD | WS_VISIBLE, 16, 64, 550, 22, Some(hwnd), None, Some(hinst.into()), None);

                for (idx, &(area, key)) in MemoryAreas::ALL_AREAS.iter().enumerate() {
                    let label = wide(match key {
                        "CombinedPageList" => "Combined page list",
                        "ModifiedFileCache" => "Modified file cache",
                        "ModifiedPageList" => "Modified page list",
                        "RegistryCache" => "Registry cache",
                        "StandbyList" => "Standby list",
                        "StandbyListLowPriority" => "Standby list (low priority)",
                        "SystemFileCache" => "System file cache",
                        "WorkingSet" => "Working set",
                        _ => key,
                    });
                    let settings = state().lock().unwrap().settings.clone();
                    if let Ok(control) = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("BUTTON"), PCWSTR(label.as_ptr()),
                        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(0x00000003),
                        16, 96 + idx as i32 * 25, 250, 21, Some(hwnd),
                        Some(HMENU((ID_AREA_BASE + idx as i32) as *mut std::ffi::c_void)), Some(hinst.into()), None)
                    {
                        set_checked(control, settings.memory_areas.contains(area));
                    }
                }

                if let Ok(control) = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("BUTTON"), w!("Run on startup"),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(0x00000003),
                    290, 96, 250, 21, Some(hwnd), Some(HMENU(ID_STARTUP as *mut std::ffi::c_void)), Some(hinst.into()), None)
                { set_checked(control, state().lock().unwrap().settings.run_on_startup); }

                if let Ok(control) = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("BUTTON"), w!("Close after optimization"),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(0x00000003),
                    290, 121, 250, 21, Some(hwnd), Some(HMENU(ID_CLOSE_AFTER as *mut std::ffi::c_void)), Some(hinst.into()), None)
                { set_checked(control, state().lock().unwrap().settings.close_after_optimization); }

                let _ = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("BUTTON"), w!("Dark / Light"),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    290, 146, 250, 28, Some(hwnd), Some(HMENU(ID_THEME as *mut std::ffi::c_void)), Some(hinst.into()), None);

                let _ = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("BUTTON"), w!("Compact"),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                    290, 178, 250, 28, Some(hwnd), Some(HMENU(ID_COMPACT as *mut std::ffi::c_void)), Some(hinst.into()), None);

                let _ = CreateWindowExW(WINDOW_EX_STYLE::default(), w!("BUTTON"), w!("Optimize memory"),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(0x00000001),
                    16, 300, 524, 38, Some(hwnd), Some(HMENU(ID_OPTIMIZE as *mut std::ffi::c_void)), Some(hinst.into()), None);

                let _ = status;
                let _ = SetTimer(Some(hwnd), STATUS_TIMER, MEMORY_TIMER_MS, None);
            }
        }
        WM_TIMER => {
            let _ = query_memory_info();
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xffff) as i32;
            match id {
                ID_OPTIMIZE => {
                    let settings = state().lock().unwrap().settings.clone();
                    state().lock().unwrap().status = "Optimizing...".to_string();
                    update_status(hwnd);
                    let report = optimize_memory(settings.memory_areas, OptimizationReason::Manual, &settings, |_, _| {});
                    trim_own_working_set();
                    let freed = if report.freed_physical_bytes > 0 { format_bytes_string(report.freed_physical_bytes as u64) } else { "0 B".to_string() };
                    state().lock().unwrap().status = format!("Memory optimized: {freed} in {} ms", report.duration_ms);
                    update_status(hwnd);
                    if state().lock().unwrap().settings.close_after_optimization {
                        unsafe { let _ = DestroyWindow(hwnd); }
                    }
                }
                ID_STARTUP => {
                    if let Some(control) = dlg_item(hwnd, ID_STARTUP) {
                        let enabled = checked(control);
                        let mut state = state().lock().unwrap();
                        state.settings.run_on_startup = enabled;
                        let _ = wmc_platform::set_run_on_startup(enabled);
                        let _ = state.settings.save();
                    }
                }
                ID_CLOSE_AFTER => {
                    if let Some(control) = dlg_item(hwnd, ID_CLOSE_AFTER) {
                        let mut state = state().lock().unwrap();
                        state.settings.close_after_optimization = checked(control);
                        let _ = state.settings.save();
                    }
                }
                ID_COMPACT => {
                    unsafe { let _ = SetWindowPos(hwnd, None, 0, 0, 570, 390, SWP_NOMOVE | SWP_NOZORDER); };
                }
                ID_THEME => {
                    let mut state = state().lock().unwrap();
                    state.settings.theme = match state.settings.theme {
                        wmc_core::ThemeMode::Dark => wmc_core::ThemeMode::Light,
                        wmc_core::ThemeMode::Light => wmc_core::ThemeMode::Dark,
                    };
                    let _ = state.settings.save();
                }
                id if (ID_AREA_BASE..ID_AREA_BASE + 8).contains(&id) => {
                    let idx = (id - ID_AREA_BASE) as usize;
                    if let (Some(&(area, _)), Some(control)) = (MemoryAreas::ALL_AREAS.get(idx), dlg_item(hwnd, id)) {
                        let mut state = state().lock().unwrap();
                        if checked(control) { state.settings.memory_areas.insert(area); } else { state.settings.memory_areas.remove(area); }
                        let _ = state.settings.save();
                    }
                }
                _ => {}
            }
        }
        WM_DESTROY => unsafe { let _ = KillTimer(Some(hwnd), STATUS_TIMER); PostQuitMessage(0); },
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

fn main() -> windows::core::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a.eq_ignore_ascii_case("--service") || a.eq_ignore_ascii_case("/service")) {
        return wmc_platform::run_windows_service().map_err(|_| windows::core::Error::from_thread());
    }
    if args.iter().any(|a| a.eq_ignore_ascii_case("--reset") || a.eq_ignore_ascii_case("/reset")) {
        let _ = Settings::default().save();
        return Ok(());
    }
    if args.iter().any(|a| a.eq_ignore_ascii_case("--clean") || a.eq_ignore_ascii_case("--optimize") || a.eq_ignore_ascii_case("--all") || a.eq_ignore_ascii_case("/optimize")) {
        let settings = Settings::load();
        let report = optimize_memory(settings.memory_areas, OptimizationReason::Manual, &settings, |_, _| {});
        trim_own_working_set();
        let freed = if report.freed_physical_bytes > 0 { format_bytes_string(report.freed_physical_bytes as u64) } else { "0 B".to_string() };
        println!("{APP_TITLE}: freed {freed} in {} ms", report.duration_ms);
        return Ok(());
    }

    let _guard = acquire_single_instance().ok_or_else(windows::core::Error::from_thread)?;
    let _ = STATE.set(Arc::new(Mutex::new(AppState { settings: Settings::load(), status: "Ready".to_string() })));
    trim_own_working_set();

    let hinst = unsafe { GetModuleHandleW(None)? };
    let class_name = w!("WMCWin32Window");
    let icon_path = wide("resources\\Images\\win-memory-cleaner.ico");

    unsafe {
        let icon_handle = LoadImageW(Some(hinst.into()), PCWSTR(icon_path.as_ptr()), GDI_IMAGE_TYPE(1), 32, 32, IMAGE_FLAGS(0x10)).unwrap_or_default();
        let icon = HICON(icon_handle.0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: hinst.into(),
            hIcon: icon,
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0 as *mut std::ffi::c_void),
            lpszClassName: class_name,
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 { return Err(windows::core::Error::from_thread()); }

        let title = wide(APP_TITLE);
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE::default(), class_name, PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 570, 390,
            None, None, Some(hinst.into()), None)?;

        if state().lock().unwrap().settings.always_on_top { let _ = wmc_platform::set_window_always_on_top(hwnd); }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}
