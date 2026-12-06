//! README ekran görüntüleri: pencere açmadan (headless, WGPU) gerçek arayüzü çizer.
//!
//! `cargo run -p hawk-hub --release --features shots -- --demo --shots docs/screenshots`

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{px, size, AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions};
use hm220::Button;
use mouse3d::Variant;

use crate::app::{Hub, Page};
use crate::theme::{Mode, Theme};

struct Shot {
    file: &'static str,
    page: Page,
    mode: Mode,
    variant: Variant,
    /// LED animasyon saatini sabitle (nefes efektinin parlak anı).
    clock: f32,
    setup: fn(&mut Hub),
}

const W: f32 = 1280.;
const H: f32 = 820.;
const SCALE: f32 = 2.;

fn noop(_: &mut Hub) {}

fn shots() -> Vec<Shot> {
    vec![
        Shot { file: "overview-dark", page: Page::Overview, mode: Mode::Dark, variant: Variant::Black, clock: 2.0, setup: noop },
        Shot { file: "overview-light", page: Page::Overview, mode: Mode::Light, variant: Variant::White, clock: 2.0, setup: noop },
        Shot { file: "performance", page: Page::Performance, mode: Mode::Dark, variant: Variant::Black, clock: 2.0, setup: noop },
        Shot { file: "lighting", page: Page::Lighting, mode: Mode::Dark, variant: Variant::Black, clock: 2.0, setup: noop },
        Shot { file: "lighting-light", page: Page::Lighting, mode: Mode::Light, variant: Variant::Pink, clock: 2.0, setup: noop },
        Shot {
            file: "buttons",
            page: Page::Buttons,
            mode: Mode::Dark,
            variant: Variant::Black,
            clock: 2.0,
            setup: |h| h.sel_button = Button::Back,
        },
        Shot {
            file: "buttons-light",
            page: Page::Buttons,
            mode: Mode::Light,
            variant: Variant::Red,
            clock: 2.0,
            setup: |h| h.sel_button = Button::Left,
        },
        Shot { file: "macros", page: Page::Macros, mode: Mode::Dark, variant: Variant::Black, clock: 2.0, setup: noop },
        Shot { file: "profiles", page: Page::Profiles, mode: Mode::Dark, variant: Variant::Black, clock: 2.0, setup: noop },
        Shot { file: "developer", page: Page::Developer, mode: Mode::Dark, variant: Variant::Black, clock: 2.0, setup: noop },
        Shot { file: "settings-light", page: Page::Settings, mode: Mode::Light, variant: Variant::White, clock: 2.0, setup: noop },
    ]
}

pub fn run(dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let only: Option<Vec<String>> = std::env::var("HAWK_HUB_SHOTS").ok().map(|s| s.split(',').map(str::to_string).collect());
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        Arc::new(crate::icons::Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(gpui_kit::init);
    cx.update(|cx| {
        let _ = cx.text_system().add_fonts(crate::FONTS.iter().map(|f| Cow::Borrowed(*f)).collect());
    });
    cx.allow_parking();

    for s in shots() {
        if only.as_ref().is_some_and(|o| !o.iter().any(|f| f == s.file)) {
            continue;
        }
        cx.update(|cx| cx.set_global(Theme::of(s.mode)));
        let (backend, events) = crate::backend::Backend::new(true);
        let (page, variant) = (s.page, s.variant);
        let (handle, hub): (AnyWindowHandle, Entity<Hub>) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Default::default(), size: size(px(W), px(H)) })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    move |window, cx| cx.new(|cx| Hub::new(backend, events, page, variant, window, cx)),
                )
            })
            .expect("pencere açılamadı");
        cx.simulate_window_scale_factor_change(handle, SCALE);
        cx.update(|cx| {
            hub.update(cx, |h, _| {
                (s.setup)(h);
                h.stage.set_clock(s.clock);
            })
        });

        // Model yüklenip 3D kareler çizilene kadar çiz ve bekle.
        for _ in 0..400 {
            cx.update_window(handle, |_, window, cx| { window.refresh(); let _ = window.draw(cx); }).ok();
            cx.run_until_parked();
            cx.advance_clock(Duration::from_millis(50));
            let pending = cx.update(|cx| hub.read(cx).stage.pending());
            if !pending {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        cx.update(|cx| hub.update(cx, |h, _| h.stage.set_clock(s.clock)));
        cx.update_window(handle, |_, window, cx| { window.refresh(); let _ = window.draw(cx); }).ok();
        cx.run_until_parked();
        match cx.capture_screenshot(handle) {
            Ok(img) => {
                let path = format!("{dir}/{}.png", s.file);
                img.save(&path).expect("PNG yazılamadı");
                println!("{path}");
            }
            Err(e) => eprintln!("{}: {e}", s.file),
        }
        cx.update_window(handle, |_, window, _| window.remove_window()).ok();
        cx.run_until_parked();
    }
}
