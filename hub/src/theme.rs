//! Renk paleti: neredeyse siyah zemin, ince kenarlı kartlar ve mor vurgu. Açık tema da aynı düzende.

use gpui_kit::{hsla, rgb, rgba, App, Global, Hsla, Rgba};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Dark,
    Light,
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub mode: Mode,
    /// Pencere ve içerik zemini.
    pub bg: Rgba,
    /// Kenar çubuğu.
    pub sidebar: Rgba,
    /// Kart yüzeyi.
    pub group: Rgba,
    /// Kart içindeki ikinci katman (çip zemini, giriş kutuları).
    pub fill: Rgba,
    pub fill_2: Rgba,
    pub hover: Rgba,
    /// Kart kenarı.
    pub line: Rgba,
    /// Kart içi satır ayırıcı.
    pub separator: Rgba,
    pub text: Rgba,
    pub text_2: Rgba,
    pub text_3: Rgba,
    /// Vurgu rengi (seçim, anahtar, kaydırıcı).
    pub accent: Rgba,
    /// Vurgu üstündeki yazı.
    pub on_accent: Rgba,
    /// Seçili çip ve gezinme öğesinin zemini.
    pub selection: Rgba,
    /// Ana düğme (koyu temada beyaz).
    pub primary: Rgba,
    pub on_primary: Rgba,
    pub ok: Rgba,
    pub warn: Rgba,
    pub danger: Rgba,
    pub backdrop: Rgba,
    pub shadow: Hsla,
    /// Arka plandaki ASCII dokunun mürekkebi.
    pub ink: Rgba,
}

impl Theme {
    pub fn dark() -> Self {
        Theme {
            mode: Mode::Dark,
            bg: rgb(0x060608),
            sidebar: rgb(0x08080b),
            group: rgb(0x0e0e13),
            fill: rgb(0x16161d),
            fill_2: rgb(0x262630),
            hover: rgba(0xffffff0b),
            line: rgb(0x1d1d26),
            separator: rgb(0x181820),
            text: rgb(0xf7f7f7),
            text_2: rgb(0x8b8b91),
            text_3: rgb(0x5e5e64),
            accent: rgb(0x9b7bff),
            on_accent: rgb(0xffffff),
            selection: rgb(0x261b45),
            primary: rgb(0xf4f4f6),
            on_primary: rgb(0x08080b),
            ok: rgb(0x4ade80),
            warn: rgb(0xf2c14e),
            danger: rgb(0xf43f5e),
            backdrop: rgba(0x000000b0),
            shadow: hsla(0., 0., 0., 0.6),
            ink: rgb(0xb7a3ff),
        }
    }

    pub fn light() -> Self {
        Theme {
            mode: Mode::Light,
            bg: rgb(0xf7f7f9),
            sidebar: rgb(0xefeff3),
            group: rgb(0xffffff),
            fill: rgb(0xf1f1f5),
            fill_2: rgb(0xdcdce4),
            hover: rgba(0x0000000a),
            line: rgb(0xe2e2ea),
            separator: rgb(0xececf2),
            text: rgb(0x141414),
            text_2: rgb(0x6f6f6b),
            text_3: rgb(0x9a9a96),
            accent: rgb(0x7046e8),
            on_accent: rgb(0xffffff),
            selection: rgb(0xebe4ff),
            primary: rgb(0x141414),
            on_primary: rgb(0xffffff),
            ok: rgb(0x16a34a),
            warn: rgb(0xc98a06),
            danger: rgb(0xe11d48),
            backdrop: rgba(0x00000040),
            shadow: hsla(0., 0., 0., 0.1),
            ink: rgb(0x5b3fc4),
        }
    }

    pub fn of(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self::dark(),
            Mode::Light => Self::light(),
        }
    }

    pub fn is_dark(&self) -> bool {
        self.mode == Mode::Dark
    }
}

impl Global for Theme {}

pub fn theme(cx: &App) -> Theme {
    *cx.global::<Theme>()
}

/// "#rrggbb" → Rgba; bozuksa gri.
pub fn hex(s: &str) -> Rgba {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0x808080);
    rgb(v)
}

/// Saydamlık uygulanmış renk.
pub fn alpha(c: Rgba, a: f32) -> Rgba {
    Rgba { a, ..c }
}

/// Simge kutuları için renkler (profiller, uyarılar).
pub mod tile {
    pub const BLUE: u32 = 0x4ea8ff;
    pub const PINK: u32 = 0xff5c8a;
    pub const ORANGE: u32 = 0xf2a03d;
    pub const PURPLE: u32 = 0x9b7bff;
    pub const RED: u32 = 0xf43f5e;
}

pub const SANS: &str = "Inter";
pub const MONO: &str = "JetBrains Mono";
