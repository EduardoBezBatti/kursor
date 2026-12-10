use tray_icon::menu::{Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub struct AppTray {
    tray: TrayIcon,
    pub id_settings: MenuId,
    pub id_reload: MenuId,
    pub id_exit: MenuId,
}

impl AppTray {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let menu = Menu::new();
        let item_settings = MenuItem::new("Configurações", true, None);
        let item_reload = MenuItem::new("Recarregar", true, None);
        let item_exit = MenuItem::new("Sair", true, None);

        let id_settings = item_settings.id().clone();
        let id_reload = item_reload.id().clone();
        let id_exit = item_exit.id().clone();

        menu.append(&item_settings)?;
        menu.append(&item_reload)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&item_exit)?;

        let icon = build_tray_icon()?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("mouse-setas")
            .with_icon(icon)
            .build()?;

        Ok(Self {
            tray,
            id_settings,
            id_reload,
            id_exit,
        })
    }

    pub fn set_tooltip(&self, tip: &str) {
        let _ = self.tray.set_tooltip(Some(tip));
    }
}

fn build_tray_icon() -> Result<Icon, Box<dyn std::error::Error>> {
    // 16x16 dark badge with green border/center
    let size = 16usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let border = x == 0 || y == 0 || x == size - 1 || y == size - 1;
            let cross = (x >= 6 && x <= 9 && y >= 3 && y <= 12)
                || (y >= 6 && y <= 9 && x >= 3 && x <= 12);
            if border || cross {
                rgba[idx] = 0x00;
                rgba[idx + 1] = 0xE6;
                rgba[idx + 2] = 0x76;
                rgba[idx + 3] = 0xFF;
            } else {
                rgba[idx] = 0x1E;
                rgba[idx + 1] = 0x1E;
                rgba[idx + 2] = 0x1E;
                rgba[idx + 3] = 0xFF;
            }
        }
    }
    Ok(Icon::from_rgba(rgba, size as u32, size as u32)?)
}
