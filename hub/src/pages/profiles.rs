//! Profiller: kaydet, uygula, içe/dışa aktar, programa bağla ve otomatik geçiş.

use std::path::{Path, PathBuf};

use gpui_kit::{div, img, prelude::*, px, rgb, AnyElement, Context, FontWeight, PathPromptOptions, SharedString, Window};
use hm220::{AppLink, Config, ProfileInfo, ProfileMeta};

use crate::app::{column, Confirm, Hub, ToastKind};
use crate::apps;
use crate::icons::{icon, PROFILE_ICONS};
use crate::pages::overview::led_name;
use crate::theme::{alpha, hex, theme, Theme};
use crate::ui::{self, Variant};

const COLORS: &[&str] = &["#0a84ff", "#5e5ce6", "#bf5af2", "#ff375f", "#ff453a", "#ff9f0a", "#ffd60a", "#30d158", "#40c8e0", "#8e8e93"];

/// Unix saniyesi → "gg.aa.yyyy" (UTC).
fn date(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{d:02}.{m:02}.{y}")
}

fn app_icon_path(path: &str) -> SharedString {
    SharedString::from(format!("appicon/{path}"))
}

impl Hub {
    fn update_meta(&mut self, name: &str, f: impl FnOnce(&mut ProfileMeta), cx: &mut Context<Self>) {
        let mut meta = self.profiles.iter().find(|p| p.name == name).map(|p| p.meta.clone()).unwrap_or_default();
        f(&mut meta);
        match hm220::set_profile_meta(name, meta) {
            Ok(()) => self.profiles = hm220::list_profiles(),
            Err(e) => self.toast(e.to_string(), ToastKind::Err, cx),
        }
        cx.notify();
    }

    /// Bağlı programın simgesini arka planda yükler.
    fn ensure_icon(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.app_icons.contains_key(path) {
            return;
        }
        self.app_icons.insert(path.to_string(), false);
        let p = path.to_string();
        cx.spawn(async move |this, cx| {
            let q = p.clone();
            let has = cx.background_executor().spawn(async move { apps::app_icon(&q).is_some() }).await;
            let _ = this.update(cx, |hub, cx| {
                hub.app_icons.insert(p, has);
                cx.notify();
            });
        })
        .detach();
    }

    fn load_running(&mut self, cx: &mut Context<Self>) {
        self.running = Some(Vec::new());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let list = cx.background_executor().spawn(async move { apps::running_apps() }).await;
            let _ = this.update(cx, |hub, cx| {
                for a in &list {
                    hub.app_icons.insert(a.path.clone(), a.icon.is_some());
                }
                hub.running = Some(list);
                cx.notify();
            });
        })
        .detach();
    }

    fn link_app(&mut self, profile: &str, path: String, name: String, cx: &mut Context<Self>) {
        let msg = format!("\"{profile}\" → {name}");
        self.update_meta(profile, |m| m.app = Some(AppLink { path, name }), cx);
        self.toast(msg, ToastKind::Ok, cx);
    }

    fn export_profile(&mut self, name: String, cx: &mut Context<Self>) {
        let json = match hm220::load_profile(&name) {
            Ok(c) => c.to_json(),
            Err(e) => return self.toast(e.to_string(), ToastKind::Err, cx),
        };
        let dir = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default();
        let rx = cx.prompt_for_new_path(&dir, Some(&format!("{name}.json")));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else { return };
            let result = std::fs::write(&path, json);
            let _ = this.update(cx, |hub, cx| match result {
                Ok(()) => hub.toast(format!("Dışa aktarıldı: {}", path.display()), ToastKind::Ok, cx),
                Err(e) => hub.toast(e.to_string(), ToastKind::Err, cx),
            });
        })
        .detach();
    }

    fn import_profile(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some("İçe aktar".into()) });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "İçe aktarılan".into());
            let result = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|b| Config::from_json(&b).map_err(|e| e.to_string()))
                .and_then(|c| hm220::save_profile(&name, &c).map_err(|e| e.to_string()));
            let _ = this.update(cx, |hub, cx| {
                hub.profiles = hm220::list_profiles();
                match result {
                    Ok(()) => hub.toast(format!("\"{name}\" içe aktarıldı"), ToastKind::Ok, cx),
                    Err(e) => hub.toast(format!("İçe aktarılamadı: {e}"), ToastKind::Err, cx),
                }
            });
        })
        .detach();
    }

    fn browse_app(&mut self, profile: String, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some("Bağla".into()) });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            let _ = this.update(cx, |hub, cx| {
                let name = apps::display_name(Path::new(&path));
                hub.link_app(&profile, path.to_string_lossy().into_owned(), name, cx);
            });
        })
        .detach();
    }

    fn avatar(&self, p: &ProfileInfo, size: f32) -> AnyElement {
        let color = p.meta.color.as_deref().map(hex).unwrap_or(rgb(0x8e8e93));
        let app_icon = p.meta.app.as_ref().filter(|a| self.app_icons.get(&a.path) == Some(&true)).map(|a| app_icon_path(&a.path));
        match app_icon {
            Some(i) => div()
                .size(px(size))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(img(i).size(px(size)))
                .into_any_element(),
            None => {
                let c = (((color.r * 255.) as u32) << 16) | (((color.g * 255.) as u32) << 8) | ((color.b * 255.) as u32);
                ui::tile(p.meta.icon.as_deref().unwrap_or("star"), c, size).into_any_element()
            }
        }
    }

    pub fn render_profiles(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        for p in self.profiles.clone() {
            if let Some(a) = &p.meta.app {
                self.ensure_icon(&a.path, cx);
            }
        }

        let mut rows = Vec::new();
        for p in self.profiles.clone() {
            rows.push(self.profile_row(&t, &p, cx));
        }
        if rows.is_empty() {
            rows.push(div().p(px(16.)).text_size(px(12.5)).text_color(t.text_2).child("Henüz profil yok.").into_any_element());
        }

        let save = self.handler(cx, |hub, (), _w, cx| hub.save_profile(cx));
        let import = self.handler(cx, |hub, (), _w, cx| hub.import_profile(cx));
        let save_row = ui::row(
            &t,
            "Mevcut ayarları kaydet",
            Some("DPI, ışık, tuşlar ve makrolar bir profil olarak saklanır".into()),
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().w(px(180.)).child(self.profile_name.clone()))
                .child(ui::button(&t, "save-prof", None, "Kaydet", Variant::Primary).on_click(move |_, w, cx| save((), w, cx))),
        );

        column(680.)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().flex().items_center().gap(px(8.)).child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child("Profiller")).child(ui::count(&t, self.profiles.len())))
                            .child(ui::button(&t, "import", Some("download"), "İçe aktar", Variant::Secondary).on_click(move |_, w, cx| import((), w, cx))),
                    )
                    .child(ui::group(&t, None, None, rows)),
            )
            .child(ui::group(&t, None, None, vec![save_row.into_any_element()]))
            .child(self.auto_switch_group(&t, cx))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(t.text_3)
                    .child(format!("Profil dosyaları: {}", ui::tilde(&hm220::config_dir().join("profiles")))),
            )
    }

    fn profile_row(&mut self, t: &Theme, p: &ProfileInfo, cx: &mut Context<Self>) -> AnyElement {
        let name = p.name.clone();
        let s = &p.settings;
        let dpi = s.dpi_values[s.dpi_stage.clamp(1, 5) as usize - 1];
        let n1 = name.clone();
        let apply = self.handler(cx, move |hub, (), _w, cx| match hm220::load_profile(&n1) {
            Ok(cfg) => hub.write(Some(format!("\"{n1}\" uygulandı")), cx, move |s| s.apply_config(cfg)),
            Err(e) => hub.toast(e.to_string(), ToastKind::Err, cx),
        });
        let n2 = name.clone();
        let edit = self.handler(cx, move |hub, (), _w, cx| {
            hub.editing_profile = Some(n2.clone());
            hub.running = None;
            cx.notify();
        });
        let mut detail = format!("{dpi} DPI · {} Hz · {}", s.polling_hz, led_name(s.led_mode));
        if let Some(a) = &p.meta.app {
            detail.push_str(&format!(" · {}", a.name));
        }
        let default = self.auto.default_profile.as_deref() == Some(name.as_str());
        div()
            .id(SharedString::from(format!("p-{name}")))
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(54.))
            .px(px(16.))
            .child(self.avatar(p, 30.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(t.text).child(name.clone()))
                            .when(default, |d| d.child(ui::badge("Varsayılan", t.text_2, t.fill))),
                    )
                    .child(div().text_size(px(11.5)).text_color(t.text_2).child(detail)),
            )
            .child(div().text_size(px(11.)).text_color(t.text_3).child(date(p.modified)))
            .child(ui::button(t, SharedString::from(format!("ap-{name}")), None, "Uygula", Variant::Secondary).on_click(move |_, w, cx| apply((), w, cx)))
            .child(ui::icon_button(t, SharedString::from(format!("ed-{name}")), "edit").on_click(move |_, w, cx| edit((), w, cx)))
            .into_any_element()
    }

    fn auto_switch_group(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let on = self.handler(cx, |hub, on: bool, _w, cx| {
            let mut a = hub.auto.clone();
            a.enabled = on;
            match hm220::set_auto_switch(a) {
                Ok(()) => hub.auto = hm220::auto_switch(),
                Err(e) => hub.toast(e.to_string(), ToastKind::Err, cx),
            }
            cx.notify();
        });
        let mut names: Vec<String> = vec!["Yok".into()];
        names.extend(self.profiles.iter().map(|p| p.name.clone()));
        let sel = match &self.auto.default_profile {
            None => Some(0),
            Some(d) => names.iter().position(|n| n == d),
        };
        let names2 = names.clone();
        let pick = self.handler(cx, move |hub, i: usize, _w, cx| {
            let mut a = hub.auto.clone();
            a.default_profile = if i == 0 { None } else { names2.get(i).cloned() };
            if let Err(e) = hm220::set_auto_switch(a) {
                hub.toast(e.to_string(), ToastKind::Err, cx);
            }
            hub.auto = hm220::auto_switch();
            cx.notify();
        });
        let disabled = !self.auto.enabled;
        let mut rows = vec![ui::row(
            t,
            "Programa göre otomatik geçiş",
            Some("Bağlı program öne gelince profili uygulanır".into()),
            ui::switch(t, "auto", self.auto.enabled, false, on),
        )
        .into_any_element()];
        for (i, n) in names.iter().enumerate() {
            let pick = pick.clone();
            let active = sel == Some(i);
            rows.push(
                div()
                    .id(SharedString::from(format!("def-{i}")))
                    .flex()
                    .items_center()
                    .h(px(34.))
                    .px(px(16.))
                    .when(disabled, |d| d.opacity(0.45))
                    .when(!disabled, |d| d.cursor_pointer().hover(|s| s.bg(t.hover)).on_click(move |_, w, cx| pick(i, w, cx)))
                    .child(div().flex_1().text_size(px(13.)).text_color(t.text).child(if i == 0 { "Varsayılana dönme".to_string() } else { n.clone() }))
                    .child(ui::check(t, active))
                    .into_any_element(),
            );
        }
        ui::group(t, Some("Otomatik geçiş"), Some("Başka bir programa geçildiğinde seçilen varsayılan profile dönülür."), rows).into_any_element()
    }

    /// Profil düzenleme sayfası (macOS sayfa penceresi gibi ortada açılır).
    pub fn render_profile_editor(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = theme(cx);
        let name = self.editing_profile.clone()?;
        let p = self.profiles.iter().find(|p| p.name == name)?.clone();
        let close = self.handler(cx, |hub, (), _w, cx| {
            hub.editing_profile = None;
            cx.notify();
        });
        let close2 = close.clone();

        let mut colors = div().flex().gap(px(2.));
        for (i, c) in COLORS.iter().enumerate() {
            let n = name.clone();
            let on = self.handler(cx, move |hub, (), _w, cx| hub.update_meta(&n, |m| m.color = Some(c.to_string()), cx));
            colors = colors.child(ui::swatch(&t, SharedString::from(format!("pc-{i}")), hex(c), p.meta.color.as_deref() == Some(*c), on));
        }
        let mut icons = div().flex().flex_wrap().gap(px(6.));
        for ic in PROFILE_ICONS {
            let n = name.clone();
            let on = self.handler(cx, move |hub, (), _w, cx| hub.update_meta(&n, |m| m.icon = Some(ic.to_string()), cx));
            let sel = p.meta.icon.as_deref() == Some(*ic);
            icons = icons.child(
                div()
                    .id(SharedString::from(format!("pi-{ic}")))
                    .size(px(34.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .bg(if sel { alpha(t.accent, 0.16) } else { t.fill })
                    .border_1()
                    .border_color(if sel { t.accent } else { alpha(t.accent, 0.) })
                    .hover(|s| s.bg(t.fill_2))
                    .on_click(move |_, w, cx| on((), w, cx))
                    .child(icon(ic, px(17.), if sel { t.accent } else { t.text_2 })),
            );
        }

        let n = name.clone();
        let list_running = self.handler(cx, |hub, (), _w, cx| hub.load_running(cx));
        let browse = self.handler(cx, move |hub, (), _w, cx| hub.browse_app(n.clone(), cx));
        let n = name.clone();
        let unlink = self.handler(cx, move |hub, (), _w, cx| hub.update_meta(&n, |m| m.app = None, cx));

        let mut app_rows = Vec::new();
        app_rows.push(
            ui::row(
                &t,
                "Bağlı program",
                Some(p.meta.app.as_ref().map_or("Yok".to_string(), |a| a.path.clone())),
                div()
                    .flex()
                    .gap(px(6.))
                    .when(p.meta.app.is_some(), |d| {
                        d.child(ui::button(&t, "unlink", Some("unlink"), "Kaldır", Variant::Secondary).on_click(move |_, w, cx| unlink((), w, cx)))
                    })
                    .child(ui::button(&t, "browse", Some("folder"), "Seç", Variant::Secondary).on_click(move |_, w, cx| browse((), w, cx))),
            )
            .into_any_element(),
        );
        match &self.running {
            None => app_rows.push(
                div()
                    .id("list-run")
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(36.))
                    .px(px(16.))
                    .cursor_pointer()
                    .hover(|s| s.bg(t.hover))
                    .on_click(move |_, w, cx| list_running((), w, cx))
                    .child(icon("window", px(15.), t.accent))
                    .child(div().text_size(px(13.)).text_color(t.accent).child("Çalışan programlardan seç"))
                    .into_any_element(),
            ),
            Some(list) if list.is_empty() => {
                app_rows.push(div().px(px(16.)).py(px(10.)).text_size(px(12.)).text_color(t.text_2).child("Programlar taranıyor…").into_any_element())
            }
            Some(list) => {
                for a in list.iter().take(12) {
                    let (path, an, nm) = (a.path.clone(), a.name.clone(), name.clone());
                    let on = self.handler(cx, move |hub, (), _w, cx| hub.link_app(&nm, path.clone(), an.clone(), cx));
                    let ic = (self.app_icons.get(&a.path) == Some(&true)).then(|| app_icon_path(&a.path));
                    app_rows.push(
                        div()
                            .id(SharedString::from(format!("run-{}", a.path)))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .h(px(34.))
                            .px(px(16.))
                            .cursor_pointer()
                            .hover(|s| s.bg(t.hover))
                            .on_click(move |_, w, cx| on((), w, cx))
                            .child(match ic {
                                Some(i) => img(i).size(px(20.)).into_any_element(),
                                None => icon("window", px(18.), t.text_3).into_any_element(),
                            })
                            .child(div().flex_1().text_size(px(13.)).text_color(t.text).child(a.name.clone()))
                            .into_any_element(),
                    );
                }
            }
        }

        let n_exp = name.clone();
        let export = self.handler(cx, move |hub, (), _w, cx| hub.export_profile(n_exp.clone(), cx));
        let n_del = name.clone();
        let del = self.handler(cx, move |hub, (), _w, cx| {
            let n = n_del.clone();
            hub.ask(
                Confirm {
                    title: format!("\"{n}\" silinsin mi?"),
                    body: "Profil dosyası kalıcı olarak silinir. Faredeki ayarlar değişmez.".into(),
                    action_label: "Sil".into(),
                    danger: true,
                    action: Box::new(move |hub, _w, cx| {
                        match hm220::delete_profile(&n) {
                            Ok(()) => hub.toast(format!("\"{n}\" silindi"), ToastKind::Ok, cx),
                            Err(e) => hub.toast(e.to_string(), ToastKind::Err, cx),
                        }
                        hub.editing_profile = None;
                        hub.profiles = hm220::list_profiles();
                        hub.auto = hm220::auto_switch();
                    }),
                },
                cx,
            )
        });

        Some(
            div()
                .id("editor-backdrop")
                .absolute()
                .inset_0()
                .bg(t.backdrop)
                .flex()
                .justify_center()
                .pt(px(60.))
                .on_click(move |_, w, cx| close2((), w, cx))
                .child(
                    div()
                        .id("editor")
                        .w(px(520.))
                        .max_h(px(620.))
                        .overflow_y_scroll()
                        .p(px(20.))
                        .rounded(px(14.))
                        .bg(t.bg)
                        .border_1()
                        .border_color(t.line)
                        .shadow(ui::shadow(&t, 18., 48.))
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(12.))
                                .child(self.avatar(&p, 44.))
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).text_color(t.text).child(name.clone()))
                                        .child(div().text_size(px(12.)).text_color(t.text_2).child(format!("Son değişiklik {}", date(p.modified)))),
                                ),
                        )
                        .child(ui::group(
                            &t,
                            Some("Görünüm"),
                            None,
                            vec![
                                ui::row(&t, "Renk", None, colors).into_any_element(),
                                div().p(px(12.)).child(icons).into_any_element(),
                            ],
                        ))
                        .child(ui::group(&t, Some("Program"), Some("Bu program öne geldiğinde profil otomatik uygulanır."), app_rows))
                        .child(
                            div()
                                .flex()
                                .gap(px(8.))
                                .child(ui::button(&t, "del-prof", Some("trash"), "Sil", Variant::Danger).on_click(move |_, w, cx| del((), w, cx)))
                                .child(ui::button(&t, "exp-prof", Some("upload"), "Dışa aktar", Variant::Secondary).on_click(move |_, w, cx| export((), w, cx)))
                                .child(div().flex_1())
                                .child(ui::button(&t, "close-prof", None, "Bitti", Variant::Primary).on_click(move |_, w, cx| close((), w, cx))),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn date_format() {
        assert_eq!(super::date(0), "01.01.1970");
        assert_eq!(super::date(1_700_000_000), "14.11.2023");
    }
}
