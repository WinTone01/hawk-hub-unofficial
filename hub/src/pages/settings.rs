//! Ayarlar: görünüm, eşitleme, dosyalar ve hakkında.

use gpui_kit::{div, prelude::*, px, rgb, Context, Div, FontWeight, Window};
use mouse3d::Variant;

use crate::app::{column, Confirm, Hub};
use crate::pages::overview::{variant_color, variant_name};
use crate::theme::{alpha, theme, Mode, Theme};
use crate::ui::{self, Variant as BtnVariant};

pub const REPO: &str = "https://github.com/WinTone01/hawk-hub-unofficial";

/// Tema seçimi için küçük pencere önizlemesi.
fn theme_preview(t: &Theme, mode: Mode, selected: bool) -> Div {
    let p = Theme::of(mode);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .w(px(96.))
                .h(px(62.))
                .rounded(px(8.))
                .p(px(2.))
                .border_2()
                .border_color(if selected { t.accent } else { alpha(t.accent, 0.) })
                .child(
                    div()
                        .size_full()
                        .rounded(px(6.))
                        .overflow_hidden()
                        .border_1()
                        .border_color(t.line)
                        .flex()
                        .bg(p.bg)
                        .child(div().w(px(26.)).h_full().bg(p.sidebar).p(px(4.)).flex().flex_col().gap(px(3.)).children(
                            [p.accent, p.text_3, p.text_3].map(|c| div().h(px(4.)).rounded(px(2.)).bg(c)),
                        ))
                        .child(
                            div()
                                .flex_1()
                                .p(px(5.))
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(div().h(px(14.)).rounded(px(3.)).bg(p.group))
                                .child(div().h(px(14.)).rounded(px(3.)).bg(p.group)),
                        ),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .font_weight(if selected { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                .text_color(if selected { t.text } else { t.text_2 })
                .child(if mode == Mode::Dark { "Koyu" } else { "Açık" }),
        )
}

impl Hub {
    pub fn render_settings(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let dark = t.is_dark();
        let to_dark = self.handler(cx, |hub, (), _w, cx| hub.set_theme(Mode::Dark, cx));
        let to_light = self.handler(cx, |hub, (), _w, cx| hub.set_theme(Mode::Light, cx));
        let sync = self.handler(cx, |hub, (), _w, cx| hub.write(Some("Ayarlar fareden okundu".into()), cx, |s| s.sync_from_device()));
        let apply_all = self.handler(cx, |hub, (), _w, cx| hub.write(Some("Tüm ayarlar fareye yazıldı".into()), cx, |s| s.apply_all()));
        let reset = self.handler(cx, |hub, (), _w, cx| {
            hub.ask(
                Confirm {
                    title: "Fabrika ayarlarına dönülsün mü?".into(),
                    body: "DPI, ışık, tuş atamaları ve makrolar Hawk Hub varsayılanlarına döner ve fareye yazılır. Kayıtlı profiller silinmez.".into(),
                    action_label: "Sıfırla".into(),
                    danger: true,
                    action: Box::new(|hub, _w, cx| hub.write(Some("Fabrika ayarları yüklendi".into()), cx, |s| s.reset())),
                },
                cx,
            )
        });
        let dir = hm220::config_dir();
        let dir2 = dir.clone();
        let open_dir = self.handler(cx, move |_hub, (), _w, cx| {
            let _ = std::fs::create_dir_all(&dir2);
            cx.open_url(&format!("file://{}", dir2.display()));
        });
        let models = crate::models::cache_dir();
        let models2 = models.clone();
        let open_models = self.handler(cx, move |_hub, (), _w, cx| {
            let _ = std::fs::create_dir_all(&models2);
            cx.open_url(&format!("file://{}", models2.display()));
        });
        let open_repo = self.handler(cx, |_hub, (), _w, cx| cx.open_url(REPO));

        let mut variants = div().flex().gap(px(6.));
        for v in Variant::ALL {
            let on = self.handler(cx, move |hub, (), _w, cx| hub.set_variant(v, cx));
            variants = variants.child(ui::swatch(&t, format!("sv-{}", v.key()), rgb(variant_color(v)), self.stage.variant == v, on));
        }

        let action = |id: &'static str, label: &str, v: BtnVariant, f: ui::Handler<()>| {
            ui::button(&t, id, None, label, v).on_click(move |_, w, cx| f((), w, cx))
        };

        column(640.)
            .child(ui::group(
                &t,
                Some("Görünüm"),
                None,
                vec![
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(16.))
                        .py(px(10.))
                        .child(div().text_size(px(13.)).text_color(t.text).child("Tema"))
                        .child(
                            div()
                                .flex()
                                .gap(px(10.))
                                .child(theme_preview(&t, Mode::Light, !dark).id("th-light").cursor_pointer().on_click(move |_, w, cx| to_light((), w, cx)))
                                .child(theme_preview(&t, Mode::Dark, dark).id("th-dark").cursor_pointer().on_click(move |_, w, cx| to_dark((), w, cx))),
                        )
                        .into_any_element(),
                    ui::row(&t, "3D model rengi", Some(variant_name(self.stage.variant).to_string()), variants).into_any_element(),
                ],
            ))
            .child(ui::group(
                &t,
                Some("Fare"),
                None,
                vec![
                    ui::row(&t, "Fareden oku", Some("Farenin hafızasındaki ayarları uygulamaya alır".into()), action("s-sync", "Oku", BtnVariant::Secondary, sync))
                        .into_any_element(),
                    ui::row(&t, "Tümünü yeniden yaz", Some("Kayıtlı ayarları ve makroları baştan gönderir".into()), action("s-apply", "Yaz", BtnVariant::Secondary, apply_all))
                        .into_any_element(),
                    ui::row(&t, "Fabrika ayarları", Some("Hawk Hub varsayılanlarına döner".into()), action("s-reset", "Sıfırla", BtnVariant::Danger, reset))
                        .into_any_element(),
                ],
            ))
            .child(ui::group(
                &t,
                Some("Dosyalar"),
                None,
                vec![
                    ui::row(&t, "Ayarlar ve profiller", Some(ui::tilde(&dir)), action("s-dir", "Klasörü aç", BtnVariant::Secondary, open_dir))
                        .into_any_element(),
                    ui::row(&t, "3D model önbelleği", Some(ui::tilde(&models)), action("s-models", "Klasörü aç", BtnVariant::Secondary, open_models))
                        .into_any_element(),
                ],
            ))
            .child(ui::group(
                &t,
                Some("Hakkında"),
                Some("Hawk ile bağlantısı olmayan, topluluk tarafından yazılmış açık kaynak bir araçtır. 3D model Hawk'a aittir ve ilk açılışta Hawk'ın sitesinden indirilir."),
                vec![
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .p(px(12.))
                        .child(crate::app::logo(&t, 40.))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).text_color(t.text).child("Hawk Hub Unofficial"))
                                .child(div().text_size(px(12.)).text_color(t.text_2).child(format!("Sürüm {} · MIT lisansı", env!("CARGO_PKG_VERSION")))),
                        )
                        .child(ui::button(&t, "repo", Some("github"), "GitHub", BtnVariant::Secondary).on_click(move |_, w, cx| open_repo((), w, cx)))
                        .into_any_element(),
                ],
            ))
    }
}
