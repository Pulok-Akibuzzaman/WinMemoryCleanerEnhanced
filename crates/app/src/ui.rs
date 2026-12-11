use crate::tray::TrayController;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, relative, rgb,
};
use std::time::{Duration, Instant};
use tray_icon::TrayIconEvent;
use tray_icon::menu::MenuEvent;
use wmc_core::{
    APP_TITLE, APP_VERSION, LANGUAGES, Localizer, MemoryAreas, MemoryInfo, OptimizationReason,
    OptimizationReport, Priority, Settings, ThemeMode, ThemePalette, format_bytes_string,
    parse_hex_rgb,
};
use wmc_platform::{
    is_elevated, optimize_memory, query_memory_info, set_process_priority, set_run_on_startup,
    trim_own_working_set,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Monitor,
    Settings,
}

pub struct MainView {
    settings: Settings,
    palette: ThemePalette,
    loc: Localizer,
    memory: MemoryInfo,
    elevated: bool,
    active_tab: ActiveTab,
    is_optimizing: bool,
    progress_pct: u8,
    progress_label: String,
    last_report: Option<OptimizationReport>,
    status_message: Option<String>,
    tray: Option<TrayController>,
    _hotkey_manager: Option<GlobalHotKeyManager>,
    last_interval_opt: Instant,
    last_low_mem_opt: Instant,
}

impl MainView {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = Settings::load();
        let palette = ThemePalette::load(settings.theme);
        let loc = Localizer::new(&settings.language);
        let memory = query_memory_info().unwrap_or_default();
        let elevated = is_elevated();

        set_process_priority(settings.priority);

        let tray = TrayController::new(&loc).ok();
        let hotkey_manager = Self::register_hotkey(&settings);

        let view = Self {
            settings,
            palette,
            loc,
            memory,
            elevated,
            active_tab: ActiveTab::Monitor,
            is_optimizing: false,
            progress_pct: 0,
            progress_label: String::new(),
            last_report: None,
            status_message: None,
            tray,
            _hotkey_manager: hotkey_manager,
            last_interval_opt: Instant::now(),
            last_low_mem_opt: Instant::now(),
        };

        view.start_background_loops(cx);
        view
    }

    fn register_hotkey(settings: &Settings) -> Option<GlobalHotKeyManager> {
        if !settings.hotkey_enabled {
            return None;
        }
        let manager = GlobalHotKeyManager::new().ok()?;
        let mut mods = Modifiers::empty();
        if (settings.hotkey_modifiers & 0x0002) != 0 {
            mods |= Modifiers::CONTROL;
        }
        if (settings.hotkey_modifiers & 0x0004) != 0 {
            mods |= Modifiers::SHIFT;
        }
        if (settings.hotkey_modifiers & 0x0001) != 0 {
            mods |= Modifiers::ALT;
        }
        let hotkey = HotKey::new(Some(mods), Code::KeyM);
        let _ = manager.register(hotkey);
        Some(manager)
    }

    fn start_background_loops(&self, cx: &mut Context<Self>) {
        // 1-second memory polling & auto-optimization loop
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let ok = this.update(cx, |view, cx| {
                    if let Ok(info) = query_memory_info() {
                        view.memory = info;
                    }
                    view.update_tray();
                    view.check_auto_optimization(cx);
                    cx.notify();
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();

        // 150ms tray & global hotkey event polling
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                let ok = this.update(cx, |view, cx| {
                    view.poll_tray_and_hotkey(cx);
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn update_tray(&self) {
        if let Some(tray) = &self.tray {
            let pct = self.memory.physical.used_percent().round() as u8;
            let tooltip = format!(
                "{APP_TITLE} — {}% {} ({} {})",
                pct,
                self.loc.get("Used"),
                format_bytes_string(self.memory.physical.free),
                self.loc.get("Free"),
            );
            tray.update(pct, self.is_optimizing, &self.settings, &tooltip);
        }
    }

    fn poll_tray_and_hotkey(&mut self, cx: &mut Context<Self>) {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if let Some(tray) = &self.tray {
                if event.id == tray.id_optimize {
                    self.trigger_optimize(OptimizationReason::Manual, cx);
                } else if event.id == tray.id_exit {
                    cx.quit();
                } else if event.id == tray.id_show {
                    cx.activate(true);
                }
            }
        }

        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            match event {
                TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Middle,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                } if self.settings.tray_optimize_on_middle_click => {
                    self.trigger_optimize(OptimizationReason::Manual, cx);
                }
                TrayIconEvent::DoubleClick { .. } => {
                    cx.activate(true);
                }
                _ => {}
            }
        }

        while let Ok(_event) = GlobalHotKeyEvent::receiver().try_recv() {
            self.trigger_optimize(OptimizationReason::Manual, cx);
        }
    }

    fn check_auto_optimization(&mut self, cx: &mut Context<Self>) {
        if self.is_optimizing {
            return;
        }
        if self.settings.auto_optimization_interval_mins > 0
            && self.last_interval_opt.elapsed()
                >= Duration::from_secs(u64::from(self.settings.auto_optimization_interval_mins) * 60)
        {
            self.last_interval_opt = Instant::now();
            self.trigger_optimize(OptimizationReason::Schedule, cx);
        } else if self.settings.auto_optimization_memory_usage_pct > 0
            && self.last_low_mem_opt.elapsed() >= Duration::from_secs(300)
            && self.memory.physical.free_percent()
                < f32::from(self.settings.auto_optimization_memory_usage_pct)
        {
            self.last_low_mem_opt = Instant::now();
            self.trigger_optimize(OptimizationReason::LowMemory, cx);
        }
    }

    fn trigger_optimize(&mut self, reason: OptimizationReason, cx: &mut Context<Self>) {
        if self.is_optimizing {
            return;
        }
        let areas = self.settings.memory_areas;
        if areas.is_empty() {
            return;
        }

        self.is_optimizing = true;
        self.progress_pct = 5;
        self.progress_label = self.loc.get("Optimizing").to_string();
        self.status_message = None;
        cx.notify();

        let settings_snapshot = self.settings.clone();
        cx.spawn(async move |this, cx| {
            let report = cx
                .background_executor()
                .spawn(async move {
                    optimize_memory(areas, reason, &settings_snapshot, |_, _| {})
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.is_optimizing = false;
                view.progress_pct = 100;
                view.memory = report.after;
                let freed = if report.freed_physical_bytes > 0 {
                    format_bytes_string(report.freed_physical_bytes as u64)
                } else {
                    "0 B".to_string()
                };
                view.status_message = Some(format!(
                    "{}: {} ({} ms)",
                    view.loc.get("MemoryOptimized"),
                    freed,
                    report.duration_ms
                ));
                view.last_report = Some(report);
                trim_own_working_set();
                if view.settings.show_optimization_notifications {
                    cx.show_system_notification(TrayController::notification(
                        APP_TITLE,
                        &view.status_message.clone().unwrap_or_else(|| "Memory optimization completed".to_string()),
                    ));
                }
                if view.settings.close_after_optimization {
                    cx.quit();
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save_settings(&mut self) {
        let _ = self.settings.save();
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.settings.theme = match self.settings.theme {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        };
        self.palette = ThemePalette::load(self.settings.theme);
        self.save_settings();
        cx.notify();
    }

    fn toggle_compact(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.compact_mode = !self.settings.compact_mode;
        if self.settings.compact_mode {
            window.resize(gpui::size(px(420.0), px(210.0)));
        } else {
            window.resize(gpui::size(px(460.0), px(620.0)));
        }
        self.save_settings();
        cx.notify();
    }

    fn cycle_language(&mut self, cx: &mut Context<Self>) {
        let idx = LANGUAGES
            .iter()
            .position(|(code, _, _)| *code == self.loc.language_code())
            .unwrap_or(0);
        let next = (idx + 1) % LANGUAGES.len();
        self.settings.language = LANGUAGES[next].0.to_string();
        self.loc = Localizer::new(&self.settings.language);
        self.save_settings();
        cx.notify();
    }

    fn toggle_area(&mut self, area: MemoryAreas, cx: &mut Context<Self>) {
        self.settings.memory_areas.toggle(area);
        self.save_settings();
        cx.notify();
    }

    fn render_memory_bar(
        &self,
        title: &str,
        stats: wmc_core::MemoryStats,
    ) -> impl IntoElement {
        let track_bg = rgb(parse_hex_rgb(&self.palette.secondary_background));
        let fill_bg = rgb(parse_hex_rgb(&self.palette.memory_bar_indicator_background));
        let ok_bg = rgb(parse_hex_rgb(&self.palette.memory_bar_track_background));
        let fg = rgb(parse_hex_rgb(&self.palette.secondary_foreground));
        let muted = rgb(parse_hex_rgb(&self.palette.secondary_disabled));
        let border = rgb(parse_hex_rgb(&self.palette.primary_border));

        let pct = stats.used_percent().clamp(0.0, 100.0);
        let bar_color = if pct >= f32::from(self.settings.tray_danger_level) {
            fill_bg
        } else {
            ok_bg
        };

        div()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .rounded_md()
            .bg(rgb(parse_hex_rgb(&self.palette.secondary_background)))
            .border_1()
            .border_color(border)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(SharedString::from(title.to_string())),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(fg)
                            .child(SharedString::from(format!("{pct:.1}%"))),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .h(px(10.0))
                    .rounded_sm()
                    .bg(track_bg)
                    .border_1()
                    .border_color(border)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(pct / 100.0))
                            .bg(bar_color),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .text_xs()
                    .text_color(muted)
                    .child(SharedString::from(format!(
                        "{}: {}",
                        self.loc.get("Used"),
                        format_bytes_string(stats.used)
                    )))
                    .child(SharedString::from(format!(
                        "{}: {} / {}",
                        self.loc.get("Free"),
                        format_bytes_string(stats.free),
                        format_bytes_string(stats.total)
                    ))),
            )
    }

    fn render_toggle_row(
        &self,
        id: &'static str,
        label: &str,
        checked: bool,
        on_click: impl Fn(&mut Self, &gpui::ClickEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let fg = rgb(parse_hex_rgb(&self.palette.secondary_foreground));
        let accent = rgb(parse_hex_rgb(&self.palette.accent));
        let border = rgb(parse_hex_rgb(&self.palette.secondary_border));
        let sec_bg = rgb(parse_hex_rgb(&self.palette.secondary_background));

        div()
            .id(id)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .rounded_md()
            .bg(sec_bg)
            .border_1()
            .border_color(if checked { accent } else { border })
            .cursor_pointer()
            .on_click(cx.listener(on_click))
            .child(
                div()
                    .text_sm()
                    .text_color(fg)
                    .child(SharedString::from(label.to_string())),
            )
            .child(
                div()
                    .px_2()
                    .py_0p5()
                    .rounded_sm()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .bg(if checked { accent } else { border })
                    .text_color(rgb(0xFFFFFF))
                    .child(if checked { "ON" } else { "OFF" }),
            )
    }
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg = rgb(parse_hex_rgb(&self.palette.primary_background));
        let sec_bg = rgb(parse_hex_rgb(&self.palette.secondary_background));
        let border = rgb(parse_hex_rgb(&self.palette.primary_border));
        let fg = rgb(parse_hex_rgb(&self.palette.secondary_foreground));
        let muted = rgb(parse_hex_rgb(&self.palette.secondary_disabled));
        let accent = rgb(parse_hex_rgb(&self.palette.accent));

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .pb_2()
            .border_b_1()
            .border_color(border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(fg)
                            .child(SharedString::from(format!(
                                "{APP_TITLE} v{APP_VERSION}"
                            ))),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(if self.elevated { accent } else { muted })
                            .child(if self.elevated {
                                "Administrator · Rust + GPUI (iGPU)"
                            } else {
                                "Standard User · Rust + GPUI (iGPU)"
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_1()
                    .child(
                        div()
                            .id("btn-compact")
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(sec_bg)
                            .border_1()
                            .border_color(border)
                            .text_xs()
                            .text_color(fg)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_compact(window, cx);
                            }))
                            .child(if self.settings.compact_mode {
                                self.loc.get("Expand").to_string()
                            } else {
                                self.loc.get("Collapse").to_string()
                            }),
                    )
                    .child(
                        div()
                            .id("btn-theme")
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(sec_bg)
                            .border_1()
                            .border_color(border)
                            .text_xs()
                            .text_color(fg)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_theme(cx);
                            }))
                            .child(match self.settings.theme {
                                ThemeMode::Dark => "Dark",
                                ThemeMode::Light => "Light",
                            }),
                    )
                    .child(
                        div()
                            .id("btn-settings")
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(if self.active_tab == ActiveTab::Settings {
                                accent
                            } else {
                                sec_bg
                            })
                            .border_1()
                            .border_color(border)
                            .text_xs()
                            .text_color(if self.active_tab == ActiveTab::Settings {
                                rgb(0xFFFFFF)
                            } else {
                                fg
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab = match this.active_tab {
                                    ActiveTab::Monitor => ActiveTab::Settings,
                                    ActiveTab::Settings => ActiveTab::Monitor,
                                };
                                cx.notify();
                            }))
                            .child(SharedString::from(self.loc.get("Settings").to_string())),
                    ),
            );

        let optimize_btn = div()
            .id("btn-optimize")
            .w_full()
            .py_2()
            .rounded_md()
            .bg(if self.is_optimizing { muted } else { accent })
            .text_center()
            .text_sm()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(0xFFFFFF))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.trigger_optimize(OptimizationReason::Manual, cx);
            }))
            .child(SharedString::from(if self.is_optimizing {
                format!("{}...", self.loc.get("Optimizing"))
            } else {
                self.loc.get("Optimize").to_string()
            }));

        let mut root = div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p_4()
            .gap_3()
            .bg(bg)
            .text_color(fg)
            .child(header)
            .child(self.render_memory_bar(self.loc.get("PhysicalMemory"), self.memory.physical));

        if self.settings.show_virtual_memory && !self.settings.compact_mode {
            root = root.child(
                self.render_memory_bar(self.loc.get("VirtualMemory"), self.memory.virtual_mem),
            );
        }

        if let Some(msg) = &self.status_message {
            root = root.child(
                div()
                    .px_3()
                    .py_1p5()
                    .rounded_sm()
                    .bg(sec_bg)
                    .border_1()
                    .border_color(accent)
                    .text_xs()
                    .text_color(fg)
                    .child(SharedString::from(msg.clone())),
            );
        }

        if !self.settings.compact_mode {
            match self.active_tab {
                ActiveTab::Monitor => {
                    let mut areas_grid = div().flex().flex_col().gap_1p5();
                    areas_grid = areas_grid.child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child(SharedString::from(
                                self.loc.get("MemoryAreas").to_uppercase(),
                            )),
                    );

                    for &(flag, key) in MemoryAreas::ALL_AREAS {
                        let enabled = self.settings.memory_areas.contains(flag);
                        let label = self.loc.get(key).to_string();
                        areas_grid = areas_grid.child(
                            div()
                                .id(SharedString::from(format!("area-{key}")))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_3()
                                .py_1p5()
                                .rounded_md()
                                .bg(sec_bg)
                                .border_1()
                                .border_color(if enabled { accent } else { border })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_area(flag, cx);
                                }))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(fg)
                                        .child(SharedString::from(label)),
                                )
                                .child(
                                    div()
                                        .w(px(14.0))
                                        .h(px(14.0))
                                        .rounded_sm()
                                        .border_1()
                                        .border_color(if enabled { accent } else { muted })
                                        .bg(if enabled { accent } else { bg }),
                                ),
                        );
                    }
                    root = root.child(areas_grid);
                }
                ActiveTab::Settings => {
                    let mut settings_col = div().flex().flex_col().gap_1p5();

                    settings_col = settings_col
                        .child(self.render_toggle_row(
                            "set-virtual",
                            self.loc.get("ShowVirtualMemory"),
                            self.settings.show_virtual_memory,
                            |this, _, _, cx| {
                                this.settings.show_virtual_memory =
                                    !this.settings.show_virtual_memory;
                                this.save_settings();
                                cx.notify();
                            },
                            cx,
                        ))
                        .child(self.render_toggle_row(
                            "set-startup",
                            self.loc.get("RunOnStartup"),
                            self.settings.run_on_startup,
                            |this, _, _, cx| {
                                this.settings.run_on_startup = !this.settings.run_on_startup;
                                let _ = set_run_on_startup(this.settings.run_on_startup);
                                this.save_settings();
                                cx.notify();
                            },
                            cx,
                        ))
                        .child(self.render_toggle_row(
                            "set-close-after",
                            self.loc.get("CloseAfterOptimization"),
                            self.settings.close_after_optimization,
                            |this, _, _, cx| {
                                this.settings.close_after_optimization =
                                    !this.settings.close_after_optimization;
                                this.save_settings();
                                cx.notify();
                            },
                            cx,
                        ))
                        .child(self.render_toggle_row(
                            "set-priority",
                            self.loc.get("RunOnLowPriority"),
                            self.settings.priority == Priority::Low,
                            |this, _, _, cx| {
                                this.settings.priority = if this.settings.priority == Priority::Low {
                                    Priority::Normal
                                } else {
                                    Priority::Low
                                };
                                set_process_priority(this.settings.priority);
                                this.save_settings();
                                cx.notify();
                            },
                            cx,
                        ))
                        .child(
                            div()
                                .id("btn-lang")
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(sec_bg)
                                .border_1()
                                .border_color(border)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.cycle_language(cx);
                                }))
                                .child(div().text_sm().child("Language"))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(accent)
                                        .child(SharedString::from(self.loc.language_name())),
                                ),
                        )
                        .child(
                            div()
                                .id("btn-auto-interval")
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(sec_bg)
                                .border_1()
                                .border_color(border)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let steps = [0u32, 5, 10, 15, 30, 60];
                                    let cur = steps
                                        .iter()
                                        .position(|&s| {
                                            s == this.settings.auto_optimization_interval_mins
                                        })
                                        .unwrap_or(0);
                                    this.settings.auto_optimization_interval_mins =
                                        steps[(cur + 1) % steps.len()];
                                    this.save_settings();
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .text_sm()
                                        .child(SharedString::from(
                                            self.loc.get("AutoOptimization").to_string(),
                                        )),
                                )
                                .child(div().text_xs().text_color(accent).child(
                                    SharedString::from(
                                        if self.settings.auto_optimization_interval_mins == 0 {
                                            "OFF".to_string()
                                        } else {
                                            format!(
                                                "{} min",
                                                self.settings.auto_optimization_interval_mins
                                            )
                                        },
                                    ),
                                )),
                        );

                    root = root.child(settings_col);
                }
            }
        }

        root.child(optimize_btn)
    }
}
