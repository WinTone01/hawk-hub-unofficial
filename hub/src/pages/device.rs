//! Cihaz sayfası: başlık, solda 3D fare, sağda sekmeli ayar kartları (performans, aydınlatma, tuşlar).

use std::rc::Rc;

use gpui_kit::{div, prelude::*, px, AnyElement, Context, FontWeight, Window};
use mouse3d::Part;

use crate::app::{Hub, Page};
use crate::icons::icon;
use crate::pages::buttons::{button_part, part_button};
use crate::pages::overview::variant_name;
use crate::stage::{MouseOpts, Shot};
use crate::theme::{alpha, theme};
use crate::ui::{self, Variant as BtnVariant};

const LEFT_W: f32 = 340.;

impl Hub {
    pub fn render_device(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let back = self.handler(cx, |hub, (), _w, cx| hub.go(Page::Overview, cx));
        let sync = self.handler(cx, |hub, (), _w, cx| hub.write(Some("Ayarlar fareden okundu".into()), cx, |s| s.sync_from_device()));
        let (conn, _) = self.connection_text(&t);

        let head = div()
            .flex()
            .items_center()
            .gap(px(14.))
            .mb(px(22.))
            .child(ui::icon_button(&t, "back", "arrow-left").on_click(move |_, w, cx| back((), w, cx)))
            .child(
                div()
                    .size(px(44.))
                    .flex_none()
                    .rounded(px(9.))
                    .bg(t.fill)
                    .border_1()
                    .border_color(t.line)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("mouse", px(22.), t.text_2)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(div().text_size(px(20.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child("Hawk HM220 V2"))
                    .child(div().text_size(px(12.5)).text_color(t.text_2).child(format!("Hawk · Fare · {conn}"))),
            )
            .child(self.status_pill(&t))
            .child(ui::button(&t, "dev-sync", Some("refresh"), "Fareden oku", BtnVariant::Secondary).on_click(move |_, w, cx| sync((), w, cx)));

        // Sekmeler
        let names: Vec<String> = Page::TABS.iter().map(|p| p.info().1.to_string()).collect();
        let sel = Page::TABS.iter().position(|p| *p == self.page);
        let on_tab = self.handler(cx, |hub, i: usize, _w, cx| hub.go(Page::TABS[i], cx));
        let tabs = div().flex().child(ui::segmented(&t, "tabs", &names, sel, false, on_tab));

        let content: AnyElement = match self.page {
            Page::Lighting => self.render_lighting(window, cx).into_any_element(),
            Page::Buttons => self.render_buttons(window, cx).into_any_element(),
            _ => self.render_performance(window, cx).into_any_element(),
        };

        let right = div()
            .flex_1()
            .min_w(px(420.))
            .max_w(px(640.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(tabs)
            .children(self.render_device_banner(&t, cx))
            .child(content);

        let left = self.render_device_mouse(window, cx);

        div()
            .flex()
            .flex_col()
            .child(head)
            .child(div().flex().items_start().gap(px(28.)).child(left).child(right))
    }

    /// Sol sütun: 3D fare (tuşlar sekmesinde üstten, tıklanabilir) ve altında kısa bilgi.
    fn render_device_mouse(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let t = theme(cx);
        let buttons = self.page == Page::Buttons;
        let mouse = if buttons {
            let weak = cx.entity().downgrade();
            let weak2 = weak.clone();
            let on_pick: Rc<dyn Fn(Part, &mut Window, &mut gpui_kit::App)> = Rc::new(move |p, _w, cx| {
                if let Some(b) = part_button(p) {
                    let _ = weak.update(cx, |hub, cx| {
                        hub.sel_button = b;
                        cx.notify();
                    });
                }
            });
            let on_hover: Rc<dyn Fn(Part, &mut Window, &mut gpui_kit::App)> = Rc::new(move |p, _w, cx| {
                let _ = weak2.update(cx, |hub, cx| {
                    let p = if part_button(p).is_some() { p } else { Part::None };
                    if hub.hover_part != p {
                        hub.hover_part = p;
                        cx.notify();
                    }
                });
            });
            let sel = button_part(self.sel_button);
            let hl_part = if self.hover_part != Part::None { self.hover_part } else { sel };
            let hl_color = if self.hover_part != Part::None && self.hover_part != sel { alpha(t.accent, 0.55) } else { t.accent };
            self.mouse(
                MouseOpts {
                    slot: "device-top",
                    shot: Shot::Top,
                    w: 300.,
                    h: 420.,
                    highlight: Some((hl_part, hl_color)),
                    on_pick: Some(on_pick),
                    on_hover: Some(on_hover),
                },
                window,
                cx,
            )
        } else {
            self.mouse(
                MouseOpts { slot: "device-hero", shot: Shot::Hero, w: LEFT_W, h: 380., highlight: None, on_pick: None, on_hover: None },
                window,
                cx,
            )
        };

        let s = &self.settings;
        let stage = s.dpi_stage.clamp(1, 5) as usize - 1;
        let battery = self.status.battery.and_then(|b| b.level);
        let stat = |value: String, label: &str| {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(2.))
                .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(value))
                .child(div().text_size(px(11.)).text_color(t.text_2).child(label.to_string()))
        };
        let caption = if buttons {
            "Değiştirmek için faredeki bir tuşa tıklayın".to_string()
        } else {
            format!("{} HM220 · rengi Ayarlar'dan seçin", variant_name(self.stage.variant))
        };

        div()
            .w(px(LEFT_W))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .pt(px(8.))
            .child(div().when(buttons, |d| d.cursor_pointer()).child(mouse))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .text_color(t.text_2)
                    .child(icon(if buttons { "mouse" } else { "info" }, px(13.), t.text_3))
                    .child(caption),
            )
            .child(
                ui::card(&t)
                    .w_full()
                    .flex_row()
                    .py(px(12.))
                    .child(stat(s.dpi_values[stage].to_string(), "DPI"))
                    .child(div().w(px(1.)).h(px(28.)).my_auto().bg(t.separator))
                    .child(stat(format!("{} Hz", s.polling_hz), "Raporlama"))
                    .child(div().w(px(1.)).h(px(28.)).my_auto().bg(t.separator))
                    .child(stat(battery.map_or("—".into(), |b| format!("%{b}")), "Pil")),
            )
            .into_any_element()
    }
}
