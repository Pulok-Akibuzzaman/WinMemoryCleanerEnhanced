#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tray;
mod ui;

use gpui::{AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use ui::MainView;
use wmc_core::{APP_TITLE, OptimizationReason, Settings, format_bytes_string};
use wmc_platform::{
    acquire_single_instance, optimize_memory, run_windows_service, trim_own_working_set,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a.eq_ignore_ascii_case("--service") || a.eq_ignore_ascii_case("/service")) {
        if let Err(e) = run_windows_service() {
            eprintln!("Service error: {e}");
            std::process::exit(1);
        }
        return;
    }

    if args.iter().any(|a| a.eq_ignore_ascii_case("--reset") || a.eq_ignore_ascii_case("/reset")) {
        let _ = Settings::default().save();
        return;
    }

    if args.iter().any(|a| {
        a.eq_ignore_ascii_case("--clean")
            || a.eq_ignore_ascii_case("--optimize")
            || a.eq_ignore_ascii_case("--all")
            || a.eq_ignore_ascii_case("/optimize")
    }) {
        let settings = Settings::load();
        let report = optimize_memory(
            settings.memory_areas,
            OptimizationReason::Manual,
            &settings,
            |_, _| {},
        );
        let freed = if report.freed_physical_bytes > 0 {
            format_bytes_string(report.freed_physical_bytes as u64)
        } else {
            "0 B".to_string()
        };
        println!(
            "{APP_TITLE}: freed {freed} in {} ms",
            report.duration_ms
        );
        return;
    }

    let Some(_single_instance) = acquire_single_instance() else {
        return;
    };

    let start_silent = args
        .iter()
        .any(|a| a.eq_ignore_ascii_case("--silent") || a.eq_ignore_ascii_case("/silent"));

    let initial_settings = Settings::load();
    let initial_size = if initial_settings.compact_mode {
        size(px(420.0), px(210.0))
    } else {
        size(px(460.0), px(620.0))
    };

    // Trim initial working set once startup completes
    trim_own_working_set();

    gpui_platform::application().run(move |cx| {
        let bounds = Bounds::centered(None, initial_size, cx);
        let close_to_tray = initial_settings.close_to_tray;
        let always_on_top = initial_settings.always_on_top;
        let _ = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(380.0), px(200.0))),
                show: !start_silent && !initial_settings.start_minimized,
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(APP_TITLE.into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                if always_on_top {
                    let _ = wmc_platform::set_window_always_on_top(window);
                }
                window.on_window_should_close(cx, move |_window, _cx| {
                    if close_to_tray {
                        // The tray controller keeps the process alive; closing is handled
                        // as minimize-to-tray by intercepting the close request.
                        false
                    } else {
                        true
                    }
                });
                cx.new(|cx| MainView::new(window, cx))
            },
        );
    });
}
