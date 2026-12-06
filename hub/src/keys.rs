//! GPUI tuş adları ↔ HID klavye usage kodları (HM220 makroları 4–164 aralığını kabul eder)
//! ve LED renk düzeltmesi.

const NAMED: &[(&str, u8, &str)] = &[
    ("enter", 40, "Enter"),
    ("escape", 41, "Esc"),
    ("backspace", 42, "Backspace"),
    ("tab", 43, "Tab"),
    ("space", 44, "Boşluk"),
    ("-", 45, "-"),
    ("=", 46, "="),
    ("[", 47, "["),
    ("]", 48, "]"),
    ("\\", 49, "\\"),
    (";", 51, ";"),
    ("'", 52, "'"),
    ("`", 53, "`"),
    (",", 54, ","),
    (".", 55, "."),
    ("/", 56, "/"),
    ("capslock", 57, "Caps"),
    ("printscreen", 70, "PrtSc"),
    ("scrolllock", 71, "ScrLk"),
    ("pause", 72, "Pause"),
    ("insert", 73, "Ins"),
    ("home", 74, "Home"),
    ("pageup", 75, "PgUp"),
    ("delete", 76, "Del"),
    ("end", 77, "End"),
    ("pagedown", 78, "PgDn"),
    ("right", 79, "Sağ ok"),
    ("left", 80, "Sol ok"),
    ("down", 81, "Aşağı ok"),
    ("up", 82, "Yukarı ok"),
];

/// GPUI `Keystroke::key` → HID usage.
pub fn usage(key: &str) -> Option<u8> {
    let k = key.to_ascii_lowercase();
    let b = k.as_bytes();
    if b.len() == 1 && b[0].is_ascii_lowercase() {
        return Some(b[0] - b'a' + 4);
    }
    if b.len() == 1 && b[0].is_ascii_digit() {
        return Some(if b[0] == b'0' { 39 } else { b[0] - b'1' + 30 });
    }
    if let Some(n) = k.strip_prefix('f').and_then(|x| x.parse::<u8>().ok()) {
        if (1..=12).contains(&n) {
            return Some(57 + n);
        }
    }
    NAMED.iter().find(|(n, _, _)| *n == k).map(|(_, u, _)| *u)
}

/// HID usage → okunur ad.
pub fn label(usage: u8) -> String {
    match usage {
        4..=29 => ((b'A' + usage - 4) as char).to_string(),
        30..=38 => ((b'1' + usage - 30) as char).to_string(),
        39 => "0".into(),
        58..=69 => format!("F{}", usage - 57),
        _ => NAMED
            .iter()
            .find(|(_, u, _)| *u == usage)
            .map(|(_, _, l)| l.to_string())
            .unwrap_or_else(|| format!("0x{usage:02x}")),
    }
}

/// Elle ekleme listesi için sık kullanılan tuşlar.
pub fn common() -> Vec<u8> {
    let mut v: Vec<u8> = (4..=39).collect();
    v.extend([40, 41, 42, 43, 44]);
    v.extend(58..=69);
    v.extend([79, 80, 81, 82]);
    v
}

// ── LED rengi ──────────────────────────────────────────────────────────────
// HM220 V2'nin tekerlek LED'inde yeşil kanal çok baskın: ekrandaki sarı (#ffff00) farede yeşil ≈ %25
// ile elde ediliyor (üreticinin fabrika rengi `ff 40 00`). Arayüz her zaman ekranda görünecek rengi
// gösterir; fareye giderken `to_device`, fareden okunurken `from_device` uygulanır.

const G_SCALE: f32 = 0.25;

fn parse(hex: &str) -> [u8; 3] {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}

fn format(r: f32, g: f32, b: f32) -> String {
    let c = |v: f32| v.round().clamp(0., 255.) as u8;
    format!("#{:02x}{:02x}{:02x}", c(r), c(g), c(b))
}

pub fn to_device(hex: &str) -> String {
    let [r, g, b] = parse(hex);
    format(r as f32, g as f32 * G_SCALE, b as f32)
}

pub fn from_device(hex: &str) -> String {
    let [r, g, b] = parse(hex);
    format(r as f32, g as f32 / G_SCALE, b as f32)
}

/// Hazır renkler (ekran renkleri).
pub const LED_PRESETS: &[(&str, &str)] = &[
    ("Kırmızı", "#ff0000"),
    ("Turuncu", "#ff6000"),
    ("Sarı", "#ffff00"),
    ("Yeşil", "#00ff00"),
    ("Camgöbeği", "#00ffff"),
    ("Mavi", "#0000ff"),
    ("Mor", "#8000ff"),
    ("Pembe", "#ff00ff"),
    ("Beyaz", "#ffffff"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_roundtrip() {
        for k in ["a", "z", "1", "0", "f5", "enter", "space", "left"] {
            let u = usage(k).unwrap();
            assert!(!label(u).is_empty());
        }
        assert_eq!(usage("a"), hm220::key_code("a"));
        assert_eq!(usage("f12"), hm220::key_code("f12"));
    }

    #[test]
    fn led_color() {
        assert_eq!(to_device("#ffff00"), "#ff4000");
        assert_eq!(from_device("#ff4000"), "#ffff00");
    }
}
