//! Geliştirici: ham HID frame'leri (sağlama baytları vurgulu), gönderim günlüğü ve sistem kullanımı.

use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::{div, prelude::*, px, AnyElement, Context, FontWeight, Rgba, Window};
use hm220::{Config, Report};

use crate::app::{column, Hub};
use crate::backend::report_name;
use crate::theme::{alpha, theme, Theme, MONO};
use crate::ui;

const FRAMES: &[(Report, &[usize])] = &[(Report::Dpi, &[49, 50]), (Report::Led, &[11]), (Report::Polling, &[]), (Report::Remap, &[56, 57])];

fn hex_grid(t: &Theme, bytes: &[u8], checksum: &[usize], ok: Option<bool>) -> impl IntoElement {
    let mut grid = div().flex().flex_wrap().gap(px(2.)).font_family(MONO).text_size(px(11.));
    for (i, b) in bytes.iter().enumerate() {
        let sum = checksum.contains(&i);
        let fg: Rgba = match ok {
            Some(false) => t.danger,
            _ if sum => t.accent,
            _ if *b == 0 => t.text_3,
            _ => t.text,
        };
        grid = grid.child(
            div()
                .w(px(22.))
                .h(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .when(sum, |d| d.bg(alpha(t.accent, 0.15)).font_weight(FontWeight::BOLD))
                .text_color(fg)
                .child(format!("{b:02x}")),
        );
    }
    grid
}

fn clock(ms: u64) -> String {
    let s = (ms / 1000) % 86_400;
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
}

impl Hub {
    pub fn render_developer(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let cfg = Config::load();
        let (cpu, used, total) = self.usage;
        let gib = |b: u64| b as f32 / 1024. / 1024. / 1024.;

        let meter = |label: &str, value: String, frac: f32| {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(14.))
                .rounded(px(10.))
                .bg(t.group)
                .border_1()
                .border_color(t.line)
                .child(div().text_size(px(11.5)).text_color(t.text_2).child(label.to_string()))
                .child(div().font_family(MONO).text_size(px(18.)).font_weight(FontWeight::BOLD).text_color(t.text).child(value))
                .child(
                    div()
                        .h(px(4.))
                        .rounded_full()
                        .bg(t.fill)
                        .child(div().h_full().w(gpui_kit::relative(frac.clamp(0., 1.))).rounded_full().bg(t.accent)),
                )
        };
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);

        let frames: Vec<AnyElement> = FRAMES
            .iter()
            .map(|(r, sum)| {
                let bytes = cfg.frame(*r);
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(12.))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(div().text_size(px(13.)).text_color(t.text).child(report_name(*r)))
                            .child(ui::mono(&t, format!("{} bayt", bytes.len()))),
                    )
                    .child(hex_grid(&t, &bytes, sum, None))
                    .into_any_element()
            })
            .collect();

        let log = self.backend.log();
        let mut log_rows: Vec<AnyElement> = log
            .iter()
            .take(30)
            .map(|e| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .p(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(div().size(px(7.)).rounded_full().bg(if e.ok { t.ok } else { t.danger }))
                            .child(div().flex_1().text_size(px(13.)).text_color(t.text).child(report_name(e.report)))
                            .when_some(e.error.clone(), |d, err| d.child(div().text_size(px(11.5)).text_color(t.danger).child(err)))
                            .child(ui::mono(&t, format!("{} · {} sn önce", clock(e.at), now.saturating_sub(e.at) / 1000))),
                    )
                    .child(hex_grid(&t, &e.bytes, &[], Some(e.ok)))
                    .into_any_element()
            })
            .collect();
        if log_rows.is_empty() {
            log_rows.push(div().p(px(14.)).text_size(px(12.5)).text_color(t.text_2).child("Bu oturumda henüz bir şey gönderilmedi.").into_any_element());
        }

        column(720.)
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(meter("İşlemci", format!("%{cpu:.0}"), cpu / 100.))
                    .child(meter("Bellek", format!("{:.1} / {:.1} GB", gib(used), gib(total)), used as f32 / total.max(1) as f32))
                    .child(meter("Gönderilen frame", log.len().to_string(), (log.len() as f32 / 200.).min(1.))),
            )
            .child(ui::group(&t, Some("Kayıtlı frame'ler"), Some("Mor baytlar sağlama (checksum) baytlarıdır. Ayrıntılar PROTOCOL.md'de."), frames))
            .child(ui::group(&t, Some("Gönderim günlüğü"), None, log_rows))
    }
}
