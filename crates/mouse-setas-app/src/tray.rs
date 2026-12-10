use tray_icon::menu::{Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/kursor.png");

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
            .with_tooltip("Kursor")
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
    let img = image::load_from_memory(APP_ICON_PNG)?
        .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let (w, h) = img.dimensions();
    Ok(Icon::from_rgba(img.into_raw(), w, h)?)
}
