//! Arayüz tercihleri: tema ve 3D modelin rengi, `<config_dir>/hub.json`.

use mouse3d::Variant;

use crate::theme::Mode;

fn path() -> std::path::PathBuf {
    hm220::config_dir().join("hub.json")
}

fn read() -> serde_json::Value {
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn load() -> (Mode, Variant) {
    let v = read();
    let mode = match v.get("theme").and_then(|t| t.as_str()) {
        Some("light") => Mode::Light,
        _ => Mode::Dark,
    };
    let variant = v.get("model").and_then(|m| m.as_str()).and_then(Variant::from_key).unwrap_or(Variant::Black);
    (mode, variant)
}

pub fn save(mode: Mode, variant: Variant) {
    let theme = if mode == Mode::Light { "light" } else { "dark" };
    let _ = std::fs::create_dir_all(hm220::config_dir());
    let _ = std::fs::write(path(), serde_json::json!({ "theme": theme, "model": variant.key() }).to_string());
}
