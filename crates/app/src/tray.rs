use tray_icon::menu::{Menu, MenuId, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use gpui::{SharedString, SystemNotification};
use wmc_core::{APP_TITLE, Localizer, Settings};

pub struct TrayController {
    pub _tray: TrayIcon,
    pub id_show: MenuId,
    pub id_optimize: MenuId,
    pub id_exit: MenuId,
}

impl TrayController {
    pub fn new(loc: &Localizer) -> anyhow::Result<Self> {
        let menu = Menu::new();
        let item_optimize = MenuItem::new(loc.get("Optimize"), true, None);
        let item_show = MenuItem::new(loc.get("Expand"), true, None);
        let item_exit = MenuItem::new(loc.get("Exit"), true, None);

        let id_optimize = item_optimize.id().clone();
        let id_show = item_show.id().clone();
        let id_exit = item_exit.id().clone();

        menu.append(&item_optimize)?;
        menu.append(&item_show)?;
        menu.append(&item_exit)?;

        let icon = build_badge_icon(0, false, false, false)?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(APP_TITLE)
            .with_icon(icon)
            .build()?;

        Ok(Self {
            _tray: tray,
            id_show,
            id_optimize,
            id_exit,
        })
    }

    pub fn update(&self, used_pct: u8, optimizing: bool, settings: &Settings, tooltip: &str) {
        let warning = used_pct >= settings.tray_warning_level;
        let danger = used_pct >= settings.tray_danger_level;
        if let Ok(icon) = build_badge_icon(used_pct, optimizing, warning, danger) {
            let _ = self._tray.set_icon(Some(icon));
        }
        let _ = self._tray.set_tooltip(Some(tooltip));
    }

    pub fn notification(title: &str, body: &str) -> SystemNotification {
        SystemNotification {
            tag: SharedString::from("wmc-optimization"),
            title: SharedString::from(title.to_string()),
            body: SharedString::from(body.to_string()),
            actions: Vec::new(),
        }
    }
}

/// Generate a crisp 16x16 RGBA tray icon directly in memory (zero GDI+/file overhead).
fn build_badge_icon(
    used_pct: u8,
    optimizing: bool,
    warning: bool,
    danger: bool,
) -> anyhow::Result<Icon> {
    const SIZE: usize = 16;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];

    let (r, g, b) = if optimizing {
        (0x00, 0xAE, 0xF7) // Accent blue
    } else if danger {
        (0xE0, 0x36, 0x0A) // Danger red
    } else if warning {
        (0xF5, 0x9E, 0x0B) // Warning amber
    } else {
        (0x00, 0xAA, 0x41) // Healthy green
    };

    // Draw rounded square background + inner usage fill bar
    let fill_rows = ((u32::from(used_pct.min(100)) * (SIZE as u32 - 4)) / 100) as usize;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let idx = (y * SIZE + x) * 4;
            let is_corner = (x == 0 || x == SIZE - 1) && (y == 0 || y == SIZE - 1);
            if is_corner {
                continue;
            }
            let is_border = x == 0 || x == SIZE - 1 || y == 0 || y == SIZE - 1;
            if is_border {
                rgba[idx] = r;
                rgba[idx + 1] = g;
                rgba[idx + 2] = b;
                rgba[idx + 3] = 255;
            } else {
                // Dark interior with bottom-up fill proportional to memory usage
                let row_from_bottom = (SIZE - 2).saturating_sub(y);
                if optimizing || row_from_bottom <= fill_rows {
                    rgba[idx] = r;
                    rgba[idx + 1] = g;
                    rgba[idx + 2] = b;
                    rgba[idx + 3] = 235;
                } else {
                    rgba[idx] = 0x20;
                    rgba[idx + 1] = 0x20;
                    rgba[idx + 2] = 0x20;
                    rgba[idx + 3] = 230;
                }
            }
        }
    }

    Ok(Icon::from_rgba(rgba, SIZE as u32, SIZE as u32)?)
}
