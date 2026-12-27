//! assets embedded in the executable (single-file distribution).

use eframe::egui;

pub static LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
pub static ICON_PNG: &[u8] = include_bytes!("../assets/logo.ico");
pub static ADDONS_MANIFEST_JSON: &str = include_str!("../resources/addons.json");

pub static SOUND_LAUNCH: &[u8] = include_bytes!("../assets/sounds/launch.mp3");
pub static SOUND_TOGGLE: &[u8] = include_bytes!("../assets/sounds/toggle.mp3");
pub static SOUND_NOTIFICATION: &[u8] = include_bytes!("../assets/sounds/Notification.mp3");

/// Raw bytes of a background by base name (see constants::BACKGROUNDS).
pub fn background(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "Alliance" => include_bytes!("../assets/background/alliance.jpg"),
        "Horde" => include_bytes!("../assets/background/horde.jpg"),
        "Azeroth" => include_bytes!("../assets/background/azeroth.png"),
        "Tree" => include_bytes!("../assets/background/tree.jpg"),
        "Ilidan" => include_bytes!("../assets/background/ilidan.jpg"),
        "Lich King" => include_bytes!("../assets/background/lich-king.jpg"),
        "Ragnaros" => include_bytes!("../assets/background/ragnaros.jpg"),
        _ => return None,
    })
}

/// Decodes an embedded image into an egui texture-ready image.
pub fn decode_image(bytes: &[u8]) -> Option<egui::ColorImage> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}
