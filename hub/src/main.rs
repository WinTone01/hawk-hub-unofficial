//! Hawk Hub Unofficial: GPUI (gpui-kit) ile yazılmış yerel HM220 yapılandırma arayüzü.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod apps;
mod ascii;
mod backend;
mod icons;
mod keys;
mod models;
mod pages;
mod prefs;
#[cfg(feature = "shots")]
mod shots;
mod stage;
mod text_field;
mod theme;
mod ui;

use std::borrow::Cow;

use gpui_kit::{px, size, App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions};
use mouse3d::Variant;

use crate::app::{Hub, Page};
use crate::theme::{Mode, Theme};

pub const FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"),
];

pub struct Args {
    pub demo: bool,
    pub page: Page,
    pub theme: Option<Mode>,
    pub variant: Option<Variant>,
    pub size: (f32, f32),
    /// Ekran görüntüsü dizini (`shots` özelliği).
    pub shots: Option<String>,
}

fn args() -> Args {
    let mut a = Args {
        demo: std::env::var_os("HAWK_HUB_DEMO").is_some(),
        page: Page::Overview,
        theme: None,
        variant: None,
        size: (1280., 820.),
        shots: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--demo" => a.demo = true,
            "--page" => a.page = it.next().and_then(|p| Page::parse(&p)).unwrap_or(Page::Overview),
            "--theme" => a.theme = it.next().map(|t| if t == "light" { Mode::Light } else { Mode::Dark }),
            "--model" => a.variant = it.next().and_then(|v| Variant::from_key(&v)),
            "--size" => {
                if let Some((w, h)) = it.next().as_deref().and_then(|s| s.split_once('x')) {
                    a.size = (w.parse().unwrap_or(a.size.0), h.parse().unwrap_or(a.size.1));
                }
            }
            "--shots" => a.shots = it.next(),
            "-h" | "--help" => {
                println!(
                    "hawk-hub [--demo] [--page overview|performance|lighting|buttons|macros|profiles|developer|settings]\n         [--theme dark|light] [--model black|white|red|pink] [--size WxH]"
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    a
}

/// Demo: gerçek ayarlara dokunmamak için geçici bir yapılandırma dizini.
pub fn enter_demo() {
    let dir = std::env::temp_dir().join("hawk-hub-demo");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    // Tek iş parçacıklı başlangıçta, başka thread yokken.
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
    backend::seed_demo();
}

fn main() {
    let args = args();
    if args.demo {
        enter_demo();
    }
    #[cfg(feature = "shots")]
    if let Some(dir) = args.shots.clone() {
        return shots::run(&dir);
    }
    let (saved_mode, saved_variant) = prefs::load();
    let mode = args.theme.unwrap_or(saved_mode);
    let variant = args.variant.unwrap_or(saved_variant);

    gpui_kit::application().with_assets(icons::Assets).run(move |cx: &mut App| {
        gpui_kit::init(cx);
        let _ = cx.text_system().add_fonts(FONTS.iter().map(|f| Cow::Borrowed(*f)).collect());
        cx.set_global(Theme::of(mode));
        let (backend, events) = backend::Backend::new(args.demo);
        let bounds = Bounds::centered(None, size(px(args.size.0), px(args.size.1)), cx);
        let page = args.page;
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions { title: Some("Hawk Hub Unofficial".into()), ..Default::default() }),
                window_min_size: Some(size(px(1080.), px(680.))),
                app_id: Some("hawk-hub-unofficial".into()),
                ..Default::default()
            },
            cx,
            move |window, cx| cx.new(|cx| Hub::new(backend, events, page, variant, window, cx)),
        )
        .expect("pencere açılamadı");
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
