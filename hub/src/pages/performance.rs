//! Performans sekmesi: DPI, kademeler, raporlama hızı, tepki süresi ve sensör.

use gpui_kit::{div, prelude::*, px, Context, Div, FontWeight, SharedString, Window};
use hm220::{Report, POLLING_RATES, RESPONSE_STEPS_MS};

use crate::app::Hub;
use crate::keys::from_device;
use crate::theme::{hex, theme, Theme};
use crate::ui;

const DPI_STEP: u32 = 50;

fn dpi_index(v: u32) -> usize {
    ((v.clamp(hm220::DPI_MIN, hm220::DPI_MAX) - hm220::DPI_MIN) / DPI_STEP) as usize
}

fn dpi_steps() -> usize {
    ((hm220::DPI_MAX - hm220::DPI_MIN) / DPI_STEP + 1) as usize
}

/// Kart içindeki gri açıklama.
pub fn note(t: &Theme, text: impl Into<SharedString>) -> Div {
    div().text_size(px(12.)).text_color(t.text_2).child(text.into())
}

impl Hub {
    pub fn render_performance(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let s = self.settings.clone();
        let active = s.dpi_stage.clamp(1, 5);
        let cur = s.dpi_values[active as usize - 1];

        // Hassasiyet: büyük değer, kademe çipleri ve kaydırıcı.
        let nudge = |hub: &Hub, d: i32, cx: &Context<Self>| {
            hub.handler(cx, move |hub, (), _w, cx| {
                let st = hub.settings.dpi_stage.clamp(1, 5);
                let v = hub.settings.dpi_values[st as usize - 1] as i32 + d * DPI_STEP as i32;
                hub.commit_dpi(st, v.max(0) as u32, cx);
            })
        };
        let (minus, plus) = (nudge(self, -1, cx), nudge(self, 1, cx));
        let chips: Vec<String> = s.dpi_values.iter().map(|v| v.to_string()).collect();
        let on_chip = self.handler(cx, |hub, i: usize, _w, cx| {
            let st = i as u8 + 1;
            if hub.settings.dpi_stage != st {
                hub.set_dpi_stage(st, cx);
            }
        });
        let on_slide = self.handler(cx, move |hub, i: usize, _w, cx| {
            let st = hub.settings.dpi_stage.clamp(1, 5);
            hub.commit_dpi(st, hm220::DPI_MIN + i as u32 * DPI_STEP, cx);
        });
        let sensitivity = ui::section(
            &t,
            "Hassasiyet (DPI)",
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .child(ui::step_button(&t, "dpi-minus", "minus").on_click(move |_, w, cx| minus((), w, cx)))
                        .child(div().min_w(px(90.)).flex().justify_center().text_size(px(28.)).font_weight(FontWeight::BOLD).text_color(t.text).child(cur.to_string()))
                        .child(ui::step_button(&t, "dpi-plus", "plus").on_click(move |_, w, cx| plus((), w, cx))),
                )
                .child(div().flex().child(ui::segmented(&t, "stage", &chips, Some(active as usize - 1), false, on_chip)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(div().text_size(px(11.5)).text_color(t.text_3).child("100"))
                        .child(div().flex_1().child(ui::slider(&t, "dpi-slider", dpi_index(cur), dpi_steps(), false, on_slide)))
                        .child(div().text_size(px(11.5)).text_color(t.text_3).child("12 000")),
                )
                .child(note(&t, format!("Kademe {active} etkin. Farenin DPI tuşu beş kademe arasında döner; bir çipe tıklayınca o kademe etkin olur."))),
        );

        // Kademeler: her biri için − kaydırıcı değer +.
        let mut stages = Vec::new();
        for i in 0..5usize {
            let stage = i as u8 + 1;
            let v = s.dpi_values[i];
            self.dpi_fields[i].update(cx, |f, cx| f.set_text(v.to_string(), window, cx));
            let step = |hub: &Hub, d: i32, cx: &Context<Self>| {
                hub.handler(cx, move |hub, (), _w, cx| {
                    let v = hub.settings.dpi_values[i] as i32 + d * DPI_STEP as i32;
                    hub.commit_dpi(stage, v.max(0) as u32, cx);
                })
            };
            let (minus, plus) = (step(self, -1, cx), step(self, 1, cx));
            let slide = self.handler(cx, move |hub, j: usize, _w, cx| hub.commit_dpi(stage, hm220::DPI_MIN + j as u32 * DPI_STEP, cx));
            let color = hex(&from_device(&s.dpi_colors[i]));
            stages.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(16.))
                    .py(px(9.))
                    .child(
                        div()
                            .w(px(84.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(div().size(px(8.)).rounded_full().bg(color))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(if stage == active { t.text } else { t.text_2 })
                                    .when(stage == active, |d| d.font_weight(FontWeight::SEMIBOLD))
                                    .child(format!("Kademe {stage}")),
                            ),
                    )
                    .child(ui::step_button(&t, SharedString::from(format!("st-m-{i}")), "minus").on_click(move |_, w, cx| minus((), w, cx)))
                    .child(div().flex_1().child(ui::slider(&t, SharedString::from(format!("st-s-{i}")), dpi_index(v), dpi_steps(), false, slide)))
                    .child(div().w(px(78.)).flex_none().child(self.dpi_fields[i].clone()))
                    .child(ui::step_button(&t, SharedString::from(format!("st-p-{i}")), "plus").on_click(move |_, w, cx| plus((), w, cx)))
                    .into_any_element(),
            );
        }

        let on_poll = self.handler(cx, |hub, i: usize, _w, cx| {
            let hz = POLLING_RATES[i];
            hub.settings.polling_hz = hz;
            hub.write(None, cx, move |s| {
                s.cfg.set_polling(hz)?;
                s.push(Report::Polling)
            });
        });
        let poll_opts: Vec<String> = POLLING_RATES.iter().map(|r| format!("{r} Hz")).collect();
        let poll_sel = POLLING_RATES.iter().position(|&r| r == s.polling_hz);

        let on_resp = self.handler(cx, |hub, i: usize, _w, cx| {
            let ms = RESPONSE_STEPS_MS[i];
            hub.settings.response_ms = ms;
            hub.write(None, cx, move |s| {
                s.cfg.set_response_ms(ms)?;
                s.push(Report::Led)
            });
        });
        let resp_opts: Vec<String> = RESPONSE_STEPS_MS.iter().map(|m| format!("{m} ms")).collect();
        let resp_sel = RESPONSE_STEPS_MS.iter().position(|&m| m == s.response_ms);

        let on_ripple = self.handler(cx, |hub, on: bool, _w, cx| {
            hub.settings.ripple = on;
            hub.write(None, cx, move |s| {
                s.cfg.set_ripple(on);
                s.push(Report::Dpi)
            });
        });
        let on_angle = self.handler(cx, |hub, on: bool, _w, cx| {
            hub.settings.angle_snap = on;
            hub.write(None, cx, move |s| {
                s.cfg.set_angle_snap(on);
                s.push(Report::Dpi)
            });
        });

        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(sensitivity)
            .child(ui::group(&t, Some("DPI kademeleri"), Some("100 ile 12 000 arası, 50'lik adımlarla."), stages))
            .child(ui::section(
                &t,
                "Raporlama hızı",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(div().flex().child(ui::segmented(&t, "poll", &poll_opts, poll_sel, false, on_poll)))
                    .child(note(&t, format!("Fare konumunu her {:.0} ms'de bir bildirir.", 1000. / s.polling_hz.max(1) as f32))),
            ))
            .child(ui::section(
                &t,
                "Tuş tepki süresi",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(div().flex().child(ui::segmented(&t, "resp", &resp_opts, resp_sel, false, on_resp)))
                    .child(note(&t, "Tuş sıçramasını önleyen bekleme süresi. Düşük değer daha hızlı, yüksek değer daha kararlıdır.")),
            ))
            .child(ui::group(
                &t,
                Some("Diğer ayarlar"),
                None,
                vec![
                    ui::row(&t, "Ripple denetimi", Some("Yüksek DPI'da imleç titremesini yumuşatır.".into()), ui::switch(&t, "ripple", s.ripple, false, on_ripple))
                        .into_any_element(),
                    ui::row(&t, "Açı düzeltme", Some("Elle çizilen çizgileri düz çizgilere yuvarlar.".into()), ui::switch(&t, "angle", s.angle_snap, false, on_angle))
                        .into_any_element(),
                ],
            ))
    }
}
