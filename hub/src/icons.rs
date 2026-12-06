//! Uygulamanın kendi ikon seti: 24×24 çizgi ikonlar. `icons/<ad>.svg` yolundan servis edilir;
//! GPUI SVG'yi maske olarak çizdiği için renk `text_color` ile verilir.

use std::borrow::Cow;

use gpui_kit::{svg, AssetSource, Pixels, Rgba, SharedString, Styled, Svg};

pub const ICONS: &[(&str, &str)] = &[
    // Gezinme
    ("sliders", "M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0M16 4v4M10 10v4M18 16v4"),
    ("buttons", "M12 3a6 6 0 0 0-6 6v6a6 6 0 0 0 12 0V9a6 6 0 0 0-6-6zM12 3v7M6 10h12M12 6v2"),
    ("macro", "M4 6h11M4 11h7M4 16h5M14 13l6 4-6 4z"),
    ("layers", "M12 3l9 5-9 5-9-5zM3 13l9 5 9-5M3 17.5l9 5 9-5"),
    ("terminal", "M4 5h16v14H4zM8 10l3 2-3 2M13 15h3"),
    ("gear", "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 13.5l1.6 1.2-2 3.4-1.9-.7a7 7 0 0 1-1.6.9L15 20.5h-4l-.5-2.2a7 7 0 0 1-1.6-.9l-1.9.7-2-3.4 1.6-1.2a7 7 0 0 1 0-1.9L5 10.4l2-3.4 1.9.7a7 7 0 0 1 1.6-.9L11 4.5h4l.5 2.3a7 7 0 0 1 1.6.9l1.9-.7 2 3.4-1.6 1.2a7 7 0 0 1 0 1.9z"),
    // Bağlantı ve durum
    ("usb", "M12 21V6M9 6l3-4 3 4zM12 15l-5-3V9M12 13l5-3V8M5.5 9h3M15.5 6.5h3v3h-3z"),
    ("wireless", "M12 18.5h.01M8.5 15a5 5 0 0 1 7 0M5 11.5a10 10 0 0 1 14 0M1.8 8a14.5 14.5 0 0 1 20.4 0"),
    ("bluetooth", "M7 7l10 10-5 5V2l5 5L7 17"),
    ("plug", "M9 2v6M15 2v6M7 8h10v4a5 5 0 0 1-10 0zM12 17v5"),
    ("battery", "M3 8h15v8H3zM21 11v2M6 11v2"),
    ("bolt", "M13 2L4 14h7l-1 8 9-12h-7z"),
    ("dot", "M12 12m-3 0a3 3 0 1 0 6 0a3 3 0 1 0-6 0"),
    // Genel ayarlar
    ("target", "M12 12m-8 0a8 8 0 1 0 16 0a8 8 0 1 0-16 0M12 12m-3 0a3 3 0 1 0 6 0a3 3 0 1 0-6 0M12 2v3M12 19v3M2 12h3M19 12h3"),
    ("pulse", "M3 12h4l2-6 4 12 2-6h6"),
    ("bulb", "M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.6.6 1 1.3 1 2.5h6c0-1.2.4-1.9 1-2.5A6 6 0 0 0 12 3z"),
    ("timer", "M12 13l3-3M9 2h6M12 21a8 8 0 1 0 0-16 8 8 0 0 0 0 16z"),
    ("wave", "M2 12c2-4 4-4 6 0s4 4 6 0 4-4 6 0M2 18h20"),
    ("angle", "M4 20h16M4 20L16 6M9 20a6 6 0 0 0-1.5-4"),
    // İşlemler
    ("check", "M5 12l5 5L20 7"),
    ("x", "M6 6l12 12M18 6L6 18"),
    ("plus", "M12 5v14M5 12h14"),
    ("minus", "M5 12h14"),
    ("trash", "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"),
    ("record", "M12 12m-7 0a7 7 0 1 0 14 0a7 7 0 1 0-14 0"),
    ("stop", "M7 7h10v10H7z"),
    ("upload", "M12 16V4M7 9l5-5 5 5M4 20h16"),
    ("download", "M12 4v12M7 11l5 5 5-5M4 20h16"),
    ("refresh", "M20 11a8 8 0 0 0-14.9-3M4 4v4h4M4 13a8 8 0 0 0 14.9 3M20 20v-4h-4"),
    ("reset", "M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5"),
    ("search", "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM21 21l-5-5"),
    ("save", "M5 3h11l3 3v15H5zM8 3v5h7M8 21v-7h8v7"),
    ("play", "M7 4l13 8-13 8z"),
    ("up", "M12 19V5M6 11l6-6 6 6"),
    ("down", "M12 5v14M6 13l6 6 6-6"),
    ("chevron", "M9 6l6 6-6 6"),
    ("edit", "M4 20h4L19 9l-4-4L4 16zM14 6l4 4"),
    ("link", "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"),
    ("unlink", "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7M3 3l18 18"),
    ("folder", "M3 6h6l2 2h10v11H3z"),
    ("info", "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 8h.01"),
    ("alert", "M12 3l10 18H2zM12 10v5M12 18h.01"),
    ("keyboard", "M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M7 14h10"),
    ("cpu", "M7 7h10v10H7zM10 2v3M14 2v3M10 19v3M14 19v3M2 10h3M2 14h3M19 10h3M19 14h3"),
    ("moon", "M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z"),
    ("sun", "M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10zM12 1v2M12 21v2M4.2 4.2l1.4 1.4M18.4 18.4l1.4 1.4M1 12h2M21 12h2M4.2 19.8l1.4-1.4M18.4 5.6l1.4-1.4"),
    ("window", "M3 5h18v14H3zM3 9h18M6 7h.01M9 7h.01"),
    ("palette", "M12 3a9 9 0 0 0 0 18c1.1 0 2-.9 2-2 0-.5-.2-1-.5-1.3-.3-.4-.5-.8-.5-1.3 0-1.1.9-2 2-2h2.4A4.6 4.6 0 0 0 21 9.8C21 6 17 3 12 3zM7.5 12h.01M9.5 7.5h.01M14.5 7.5h.01"),
    ("swap", "M7 4L3 8l4 4M3 8h14M17 20l4-4-4-4M21 16H7"),
    ("github", "M9 19c-4 1.5-4-2-6-2.5M15 21v-3.5c0-1 .1-1.4-.5-2 2.8-.3 5.5-1.4 5.5-6a4.6 4.6 0 0 0-1.3-3.2 4.2 4.2 0 0 0-.1-3.2s-1.1-.3-3.5 1.3a12 12 0 0 0-6.2 0C6.5 2.8 5.4 3.1 5.4 3.1a4.2 4.2 0 0 0-.1 3.2A4.6 4.6 0 0 0 4 9.5c0 4.6 2.7 5.7 5.5 6-.6.6-.6 1.2-.5 2V21"),
    // Profil simgeleri
    ("crosshair", "M12 12m-7 0a7 7 0 1 0 14 0a7 7 0 1 0-14 0M12 2v6M12 16v6M2 12h6M16 12h6"),
    ("gamepad", "M6 9h12a4 4 0 0 1 4 4v1a3 3 0 0 1-5.5 1.7L15 14H9l-1.5 1.7A3 3 0 0 1 2 14v-1a4 4 0 0 1 4-4zM7 11v3M5.5 12.5h3M16 12h.01M18 13.5h.01"),
    ("sword", "M14.5 17.5L3 6V3h3l11.5 11.5M13 19l6-6M16 16l4 4M19 21l2-2"),
    ("shield", "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"),
    ("trophy", "M8 4h8v5a4 4 0 0 1-8 0zM8 6H4a4 4 0 0 0 4 4M16 6h4a4 4 0 0 1-4 4M12 13v4M8 21h8"),
    ("flame", "M12 22a7 7 0 0 0 7-7c0-4-3-6-4-10-2 2-3 4-3 6-1-1-2-2-2-4-2 2-5 5-5 8a7 7 0 0 0 7 7z"),
    ("rocket", "M5 15c-1.5 1.3-2 5-2 5s3.7-.5 5-2M9 12a22 22 0 0 1 11-9c0 4-1 8-9 11zM9 12H5l2-4h5M12 15v4l4-2v-5"),
    ("star", "M12 3l2.8 5.7 6.2.9-4.5 4.4 1 6.2L12 17.3 6.5 20.2l1-6.2L3 9.6l6.2-.9z"),
    ("brush", "M18.4 2.6a2 2 0 0 1 3 3L12 15l-3-3zM9 12c-2 0-4 1.5-4 4 0 1.5-1 3-3 3 4 2 9 1 10-3z"),
    ("film", "M3 4h18v16H3zM7 4v16M17 4v16M3 9h4M3 15h4M17 9h4M17 15h4"),
    ("music", "M9 18V5l12-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM21 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z"),
    ("briefcase", "M3 7h18v13H3zM8 7V4h8v3M3 13h18"),
    // Kenar çubuğu
    ("mouse", "M12 3a6 6 0 0 0-6 6v6a6 6 0 0 0 12 0V9a6 6 0 0 0-6-6zM12 7v4"),
    ("gauge", "M12 14l4-5M4.5 18a9 9 0 1 1 15 0M12 14h.01"),
    ("sparkle", "M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z"),
    ("command", "M9 6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3z"),
    ("check-circle", "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 12l3 3 5-6"),
    ("chevron-down", "M6 9l6 6 6-6"),
    ("chevrons", "M8 9l4-4 4 4M8 15l4 4 4-4"),
    ("grid", "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z"),
    ("arrow-left", "M19 12H5M11 6l-6 6 6 6"),
    ("menu", "M4 7h16M4 12h16M4 17h16"),
    ("external", "M14 4h6v6M20 4l-9 9M18 14v6H4V6h6"),
    ("cube", "M12 2l9 5v10l-9 5-9-5V7zM12 12l9-5M12 12v10M12 12L3 7"),
];

/// Profil kartlarında seçilebilen simgeler.
pub const PROFILE_ICONS: &[&str] =
    &["crosshair", "gamepad", "sword", "shield", "trophy", "flame", "rocket", "star", "brush", "film", "music", "briefcase"];

fn icon_svg(path: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"#
    )
}

/// İkon ve gömülü görseller.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path.strip_prefix("icons/").and_then(|p| p.strip_suffix(".svg")) {
            return Ok(ICONS.iter().find(|(n, _)| *n == name).map(|(_, d)| Cow::Owned(icon_svg(d).into_bytes())));
        }
        if path == "logo.png" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../../packaging/hawk-hub-256.png"))));
        }
        if let Some(app) = path.strip_prefix("appicon/") {
            return Ok(crate::apps::app_icon(app).map(|i| Cow::Owned(i.bytes)));
        }
        Ok(None)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .map(|(n, _)| SharedString::from(format!("icons/{n}.svg")))
            .filter(|p| p.starts_with(path))
            .collect())
    }
}

/// `name` ikonunu `size` boyutunda, `color` renginde çizer.
pub fn icon(name: &str, size: impl Into<Pixels>, color: Rgba) -> Svg {
    let s = size.into();
    svg().path(SharedString::from(format!("icons/{name}.svg"))).size(s).flex_none().text_color(color)
}

