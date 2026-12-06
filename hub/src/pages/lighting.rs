//! Aydınlatma sekmesi: tekerlek LED'inin efekti, rengi, parlaklığı ve hızı. Soldaki 3D fare canlı önizlemedir.

use gpui_kit::{div, prelude::*, px, Context, SharedString, Window};
use hm220::{LedMode, Report};

use crate::app::Hub;
use crate::keys::{from_device, LED_PRESETS};
use crate::pages::performance::note;
use crate::theme::{hex, theme};
use crate::ui;

impl Hub {
    pub fn render_lighting(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let s = self.settings.clone();
        let stage = s.dpi_stage.clamp(1, 5) as usize - 1;
        let screen = from_device(&s.dpi_colors[stage]);
        self.hex_field.update(cx, |f, cx| f.set_text(screen.to_uppercase(), window, cx));

        let modes = [LedMode::Off, LedMode::Static, LedMode::Breathing, LedMode::Neon];
        let names: Vec<String> = modes.iter().map(|m| crate::pages::overview::led_name(*m).to_string()).collect();
        let sel = modes.iter().position(|m| *m == s.led_mode);
        let on_mode = self.handler(cx, move |hub, i: usize, _w, cx| {
            let m = modes[i];
            hub.settings.led_mode = m;
            hub.write(None, cx, move |s| {
                s.cfg.set_led_mode(m);
                s.push(Report::Led)
            });
        });
        let set_bright = |hub: &mut Hub, v: u8, cx: &mut Context<Hub>| {
            let v = v.clamp(1, hm220::LED_BRIGHTNESS_MAX);
            hub.settings.led_brightness = v;
            hub.write(None, cx, move |s| {
                s.cfg.set_led_brightness(v)?;
                s.push(Report::Led)
            });
        };
        // Hız: farede 0 en hızlı; ekranda 1 (yavaş) .. 6 (hızlı).
        let set_speed = |hub: &mut Hub, level: u8, cx: &mut Context<Hub>| {
            let v = hm220::LED_SPEED_MAX - level.min(hm220::LED_SPEED_MAX);
            hub.settings.led_speed = v;
            hub.write(None, cx, move |s| {
                s.cfg.set_led_speed(v)?;
                s.push(Report::Led)
            });
        };
        let off = s.led_mode == LedMode::Off;
        let color_dim = matches!(s.led_mode, LedMode::Off | LedMode::Neon);
        let speed_dim = matches!(s.led_mode, LedMode::Off | LedMode::Static);
        let bright = s.led_brightness.clamp(1, 8);
        let speed = hm220::LED_SPEED_MAX - s.led_speed.min(hm220::LED_SPEED_MAX);

        let mut presets = div().flex().flex_wrap().gap(px(6.));
        for (i, (_, h)) in LED_PRESETS.iter().enumerate() {
            let on = self.handler(cx, move |hub, (), _w, cx| hub.set_led_color(h, cx));
            presets = presets.child(ui::swatch(&t, format!("preset-{i}"), hex(h), screen.eq_ignore_ascii_case(h), on));
        }

        let level_row = |id: &str, label: &str, value: String, idx: usize, steps: usize, dim: bool, f: ui::Handler<usize>| {
            let (fm, fp, fs) = (f.clone(), f.clone(), f);
            let (lo, hi) = (idx.saturating_sub(1), (idx + 1).min(steps - 1));
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(16.))
                .py(px(10.))
                .when(dim, |d| d.opacity(0.45))
                .child(div().w(px(84.)).flex_none().text_size(px(13.)).text_color(t.text).child(label.to_string()))
                .child(
                    ui::step_button(&t, SharedString::from(format!("{id}-m")), "minus")
                        .when(!dim, |d| d.on_click(move |_, w, cx| fm(lo, w, cx))),
                )
                .child(div().flex_1().child(ui::slider(&t, SharedString::from(format!("{id}-s")), idx, steps, dim, fs)))
                .child(div().w(px(56.)).flex_none().flex().justify_end().text_size(px(13.)).text_color(t.text_2).child(value))
                .child(
                    ui::step_button(&t, SharedString::from(format!("{id}-p")), "plus")
                        .when(!dim, |d| d.on_click(move |_, w, cx| fp(hi, w, cx))),
                )
                .into_any_element()
        };
        let on_bright = self.handler(cx, move |hub, i: usize, _w, cx| set_bright(hub, i as u8 + 1, cx));
        let on_speed = self.handler(cx, move |hub, i: usize, _w, cx| set_speed(hub, i as u8, cx));

        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(ui::section(
                &t,
                "Efekt",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(div().flex().child(ui::segmented(&t, "led-mode", &names, sel, false, on_mode)))
                    .child(note(
                        &t,
                        match s.led_mode {
                            LedMode::Off => "Tekerlek ışığı kapalı.",
                            LedMode::Static => "Seçilen renkte sürekli yanar.",
                            LedMode::Breathing => "Seçilen renkte yavaşça söner ve yanar.",
                            LedMode::Neon => "Renkler arasında sırayla geçer.",
                        },
                    )),
            ))
            .child(ui::section(
                &t,
                "Renk",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .when(color_dim, |d| d.opacity(0.45))
                    .child(presets)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(div().size(px(32.)).flex_none().rounded(px(6.)).bg(hex(&screen)).border_1().border_color(t.line))
                            .child(div().w(px(130.)).child(self.hex_field.clone()))
                            .child(note(&t, "Özel renk (#rrggbb)")),
                    )
                    .child(note(&t, "Ekranda gördüğünüz renk farede de aynı görünsün diye yeşil kanal otomatik düzeltilir.")),
            ))
            .child(ui::group(
                &t,
                Some("Parlaklık ve hız"),
                Some("Hız yalnızca nefes ve neon efektlerinde kullanılır."),
                vec![
                    level_row("bright", "Parlaklık", format!("{bright} / 8"), bright as usize - 1, 8, off, on_bright),
                    level_row("speed", "Hız", format!("{} / 6", speed + 1), speed as usize, 6, speed_dim, on_speed),
                ],
            ))
    }
}
