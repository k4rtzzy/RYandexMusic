use tray_icon::menu::{Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ToggleWindow,
    PlayPause,
    Previous,
    Next,
    Quit,
}

pub struct TrayController {
    _tray: TrayIcon,
    toggle_id: MenuId,
    play_pause_item: MenuItem,
    play_pause_id: MenuId,
    prev_id: MenuId,
    next_id: MenuId,
    quit_id: MenuId,
}

impl TrayController {
    pub fn new() -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        if gtk::init().is_err() {
            return Err("Не удалось инициализировать GTK для системного трея".to_string());
        }
        let icon = build_icon();
        let toggle_item = MenuItem::new("Показать / Скрыть", true, None);
        let play_pause_item = MenuItem::new("Воспроизвести / Пауза", true, None);
        let prev_item = MenuItem::new("Предыдущий трек", true, None);
        let next_item = MenuItem::new("Следующий трек", true, None);
        let quit_item = MenuItem::new("Выйти", true, None);

        let toggle_id = toggle_item.id().clone();
        let play_pause_id = play_pause_item.id().clone();
        let prev_id = prev_item.id().clone();
        let next_id = next_item.id().clone();
        let quit_id = quit_item.id().clone();

        let menu = Menu::new();
        menu.append(&toggle_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator()).map_err(|e| e.to_string())?;
        menu.append(&play_pause_item).map_err(|e| e.to_string())?;
        menu.append(&prev_item).map_err(|e| e.to_string())?;
        menu.append(&next_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator()).map_err(|e| e.to_string())?;
        menu.append(&quit_item).map_err(|e| e.to_string())?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Яндекс Музыка (Native Rust)")
            .with_icon(icon)
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self {
            _tray: tray,
            toggle_id,
            play_pause_item,
            play_pause_id,
            prev_id,
            next_id,
            quit_id,
        })
    }

    pub fn set_playing(&self, is_playing: bool) {
        self.play_pause_item
            .set_text(if is_playing { "Пауза" } else { "Воспроизвести" });
    }

    pub fn resolve(&self, id: &MenuId) -> Option<TrayAction> {
        if id == &self.toggle_id {
            Some(TrayAction::ToggleWindow)
        } else if id == &self.play_pause_id {
            Some(TrayAction::PlayPause)
        } else if id == &self.prev_id {
            Some(TrayAction::Previous)
        } else if id == &self.next_id {
            Some(TrayAction::Next)
        } else if id == &self.quit_id {
            Some(TrayAction::Quit)
        } else {
            None
        }
    }
}

fn build_icon() -> Icon {
    const PNG_BYTES: &[u8] = include_bytes!("../assets/icon_64.png");
    if let Ok(img) = image::load_from_memory(PNG_BYTES) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if let Ok(icon) = Icon::from_rgba(rgba.into_raw(), w, h) {
            return icon;
        }
    }
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = (y * size + x) * 4;
            if dist <= 14.0 {
                rgba[idx] = 0xFF;
                rgba[idx + 1] = 0xCC;
                rgba[idx + 2] = 0x00;
                rgba[idx + 3] = 0xFF;
            }
        }
    }
    Icon::from_rgba(rgba, size as u32, size as u32).expect("valid tray icon")
}
