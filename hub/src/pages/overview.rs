//! Genel bakış: 3D fare, bağlantı, pil ve diğer sayfalara kısayollar.

use gpui_kit::{div, prelude::*, px, AnyElement, Context, FontWeight, Window};
use hm220::LedMode;
use mouse3d::Variant;

use crate::app::{Hub, Page};
use crate::icons::icon;
use crate::keys::from_device;
use crate::stage::{MouseOpts, Shot};
use crate::theme::{alpha, hex, theme, Theme, MONO};
use crate::ui::{self, Variant as BtnVariant};

pub fn led_name(m: LedMode) -> &'static str {
    match m {
        LedMode::Off => "Kapalı",
        LedMode::Neon => "Neon",
        LedMode::Static => "Sabit",
        LedMode::Breathing => "Nefes",
    }
}

pub fn variant_name(v: Variant) -> &'static str {
    match v {
        Variant::Black => "Siyah",
        Variant::White => "Beyaz",
        Variant::Red => "Kırmızı",
        Variant::Pink => "Pembe",
    }
}

pub fn variant_color(v: Variant) -> u32 {
    match v {
        Variant::Black => 0x1d1d1f,
        Variant::White => 0xf2f2f2,
        Variant::Red => 0xd92b2b,
        Variant::Pink => 0xf4b6c2,
    }
}

impl Hub {
    pub fn render_overview(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let s = self.settings.clone();
        let stage = s.dpi_stage.clamp(1, 5) as usize - 1;
        let dpi = s.dpi_values[stage];
        let led = hex(&from_device(&s.dpi_colors[stage]));
        let connected = self.connected();
        let battery = self.status.battery.and_then(|b| b.level);

        let mouse = self.mouse(
            MouseOpts { slot: "hero", shot: Shot::Hero, w: 300., h: 250., highlight: None, on_pick: None, on_hover: None },
            window,
            cx,
        );

        // Cihaz kartı
        let (conn_icon, conn) = match (&self.status.device, self.status.bluetooth) {
            (Some(d), _) if d.wireless => ("wireless", "2.4 GHz"),
            (Some(_), _) => ("usb", "Kablolu"),
            (None, true) => ("bluetooth", "Bluetooth"),
            (None, false) => ("plug", "Bağlı değil"),
        };
        let meta = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .text_size(px(12.))
            .text_color(t.text_2)
            .child(div().flex().items_center().gap(px(5.)).child(icon(conn_icon, px(14.), t.text_2)).child(conn))
            .when_some(battery, |d, b| {
                let c = if b <= 15 {
                    t.danger
                } else if b <= 35 {
                    t.warn
                } else {
                    t.ok
                };
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .h(px(22.))
                        .px(px(7.))
                        .rounded(px(5.))
                        .bg(alpha(c, 0.12))
                        .text_color(c)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(icon(if self.status.battery.is_some_and(|b| b.charging) { "bolt" } else { "battery" }, px(14.), c))
                        .child(format!("%{b}")),
                )
            })
            .when(connected, |d| d.child(format!("{} Hz", s.polling_hz)));
        let configure = self.handler(cx, |hub, (), _w, cx| hub.go(Page::Performance, cx));
        let device = ui::card(&t)
            .w(px(340.))
            .flex_none()
            .p(px(20.))
            .gap(px(6.))
            .when(connected, |d| d.border_color(alpha(t.accent, 0.55)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .child(div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child("Hawk HM220 V2"))
                    .child(self.status_pill(&t)),
            )
            .child(div().text_size(px(12.)).text_color(t.text_2).child("Hawk · Fare"))
            .child(div().mt(px(4.)).child(meta))
            .child(div().flex().justify_center().py(px(10.)).child(mouse))
            .child(
                ui::button(&t, "configure", None, "Yapılandır", BtnVariant::Primary)
                    .w_full()
                    .on_click(move |_, w, cx| configure((), w, cx)),
            );

        // Kısayollar
        let link = |hub: &Hub, page: Page, detail: String, dot: Option<gpui_kit::Rgba>, cx: &Context<Self>| -> AnyElement {
            let (ic, title) = page.info();
            let go = hub.handler(cx, move |hub, (), _w, cx| hub.go(page, cx));
            div()
                .id(format!("ov-{title}"))
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(16.))
                .py(px(12.))
                .cursor_pointer()
                .hover(|s| s.bg(t.hover))
                .on_click(move |_, w, cx| go((), w, cx))
                .child(icon(ic, px(18.), t.text_2))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(t.text).child(title))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_size(px(11.5))
                                .text_color(t.text_2)
                                .when_some(dot, |d, c| d.child(div().size(px(7.)).rounded_full().bg(c)))
                                .child(detail),
                        ),
                )
                .child(ui::chevron(&t))
                .into_any_element()
        };
        let custom = s.buttons.iter().filter(|b| b.code != default_code(b.button) || b.macro_id.is_some()).count();
        let lit = s.led_mode != LedMode::Off;
        let led_detail = if lit { format!("{} · {}", led_name(s.led_mode), from_device(&s.dpi_colors[stage]).to_uppercase()) } else { "Kapalı".into() };
        let links = vec![
            link(self, Page::Performance, format!("{dpi} DPI · {} Hz · {} ms", s.polling_hz, s.response_ms), None, cx),
            link(self, Page::Lighting, led_detail, lit.then_some(led), cx),
            link(self, Page::Buttons, if custom == 0 { "Varsayılan atamalar".into() } else { format!("{custom} özel atama") }, None, cx),
            link(self, Page::Macros, format!("{} makro · 32 yuva", s.macros.len()), None, cx),
            link(self, Page::Profiles, format!("{} profil", self.profiles.len()), None, cx),
        ];
        let mut shortcuts = ui::card(&t).overflow_hidden();
        for (i, l) in links.into_iter().enumerate() {
            if i > 0 {
                shortcuts = shortcuts.child(div().h(px(1.)).bg(t.separator));
            }
            shortcuts = shortcuts.child(l);
        }

        // Model rengi
        let mut variants = div().flex().gap(px(6.));
        for v in Variant::ALL {
            let on = self.handler(cx, move |hub, (), _w, cx| hub.set_variant(v, cx));
            variants = variants.child(ui::swatch(&t, format!("var-{}", v.key()), gpui_kit::rgb(variant_color(v)), self.stage.variant == v, on));
        }
        let info = ui::group(
            &t,
            Some("Cihaz"),
            None,
            vec![
                ui::row(&t, "Bağlantı", None, ui::value(&t, self.connection_kind())).into_any_element(),
                ui::row(&t, "Pil", None, battery_bar(&t, battery, self.status.battery.is_some_and(|b| b.charging))).into_any_element(),
                ui::row(&t, "Model rengi", None, variants).into_any_element(),
            ],
        );

        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .children(self.render_device_banner(&t, cx).map(|b| div().max_w(px(696.)).child(b)))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(16.))
                    .child(device)
                    .child(div().w(px(340.)).flex_none().flex().flex_col().gap(px(16.)).child(shortcuts).child(info)),
            )
    }

    fn connection_kind(&self) -> &'static str {
        match (&self.status.device, self.status.bluetooth) {
            (Some(d), _) if d.wireless => "2.4 GHz alıcı",
            (Some(_), _) => "USB kablo",
            (None, true) => "Bluetooth LE",
            (None, false) => "Bağlı değil",
        }
    }
}

pub fn default_code(b: hm220::Button) -> u8 {
    match b {
        hm220::Button::Left => 2,
        hm220::Button::Right => 3,
        hm220::Button::Middle => 4,
        hm220::Button::Back => 5,
        hm220::Button::Forward => 6,
    }
}

fn battery_bar(t: &Theme, level: Option<u8>, charging: bool) -> impl IntoElement {
    let Some(l) = level else {
        return div().child(ui::value(t, "—"));
    };
    let c = if l <= 15 {
        t.danger
    } else if l <= 35 {
        t.warn
    } else {
        t.ok
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .when(charging, |d| d.child(icon("bolt", px(13.), t.warn)))
        .child(
            div()
                .w(px(26.))
                .h(px(12.))
                .p(px(1.5))
                .rounded(px(3.5))
                .border_1()
                .border_color(t.text_3)
                .child(div().h_full().w(gpui_kit::relative(l as f32 / 100.)).rounded(px(1.5)).bg(c)),
        )
        .child(div().font_family(MONO).text_size(px(12.)).text_color(t.text_2).child(format!("%{l}")))
}
