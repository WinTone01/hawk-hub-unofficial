//! Makrolar: kitaplık, klavyeden kayıt, adım düzenleme ve fareye yükleme.

use std::time::{Duration, Instant};

use gpui_kit::{div, prelude::*, px, Animation, AnimationExt, AnyElement, Context, FontWeight, KeyDownEvent, SharedString, Window};
use hm220::{Button, Macro, MacroStep};

use crate::app::{column, free_slot, Confirm, Hub, ToastKind};
use crate::icons::icon;
use crate::keys;
use crate::pages::buttons::button_label;
use crate::theme::{alpha, theme, tile, Theme, MONO};
use crate::ui::{self, Variant};

const MAX_STEPS: usize = 25;

/// Cihaz sınırı: her adım 2 olay, 127 ms üstü bekleme +1 olay; en fazla 50 olay.
fn events(steps: &[MacroStep]) -> usize {
    steps.iter().map(|s| if s.delay > 127 { 3 } else { 2 }).sum()
}

const TARGETS: [Button; 5] = [Button::Back, Button::Forward, Button::Middle, Button::Right, Button::Left];

impl Hub {
    fn new_macro(&mut self, cx: &mut Context<Self>) {
        self.draft.editing = None;
        self.draft.slot = free_slot(&self.settings);
        self.draft.repeat = 1;
        self.draft.steps.clear();
        self.draft.recording = false;
        self.macro_name.update(cx, |f, cx| f.clear(cx));
        cx.notify();
    }

    pub fn edit_macro(&mut self, m: &Macro, window: &mut Window, cx: &mut Context<Self>) {
        self.draft.editing = Some(m.id);
        self.draft.slot = m.id;
        self.draft.repeat = m.repeat.max(1);
        self.draft.steps = m.steps.clone();
        self.draft.recording = false;
        if let Some(b) = self.settings.buttons.iter().find(|b| b.macro_id == Some(m.id)) {
            self.draft.target = b.button;
        }
        let name = m.name.clone();
        self.macro_name.update(cx, |f, cx| f.set_text(name, window, cx));
        cx.notify();
    }

    fn on_record_key(&mut self, ev: &KeyDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        if !self.draft.recording || ev.is_held {
            return;
        }
        cx.stop_propagation();
        let Some(key) = keys::usage(&ev.keystroke.key) else {
            return self.toast(format!("\"{}\" makroda desteklenmiyor", ev.keystroke.key), ToastKind::Err, cx);
        };
        let now = Instant::now();
        if let (Some(last), Some(prev)) = (self.draft.last_key, self.draft.steps.last_mut()) {
            prev.delay = (now - last).as_millis().min(10_000) as u16;
        }
        self.draft.last_key = Some(now);
        self.draft.steps.push(MacroStep { key, delay: 50 });
        if self.draft.steps.len() >= MAX_STEPS {
            self.draft.recording = false;
            self.toast("25 adım sınırına ulaşıldı", ToastKind::Info, cx);
        }
        cx.notify();
    }

    fn upload_draft(&mut self, cx: &mut Context<Self>) {
        self.draft.recording = false;
        if self.draft.steps.is_empty() {
            return self.toast("Önce adım ekleyin", ToastKind::Err, cx);
        }
        if events(&self.draft.steps) > 50 {
            return self.toast("Makro 50 olay sınırını aşıyor; adım veya uzun bekleme sayısını azaltın", ToastKind::Err, cx);
        }
        let def = Macro {
            id: self.draft.slot,
            name: self.macro_name.read(cx).text().trim().to_string(),
            repeat: self.draft.repeat,
            mode: 0,
            steps: self.draft.steps.clone(),
        };
        let target = self.draft.target;
        let run = move |hub: &mut Hub, cx: &mut Context<Hub>| {
            hub.draft.editing = Some(def.id);
            let msg = format!("Makro {} yüklendi → {}", def.id, button_label(target));
            let def = def.clone();
            hub.write(Some(msg), cx, move |s| s.upload_macro(target, def));
        };
        if target == Button::Left {
            self.ask(
                Confirm {
                    title: "Sol tıka makro atansın mı?".into(),
                    body: "Sol tıka makro atamak fareyi kullanılmaz hale getirebilir.".into(),
                    action_label: "Ata".into(),
                    danger: true,
                    action: Box::new(move |hub, _w, cx| run(hub, cx)),
                },
                cx,
            );
        } else {
            run(self, cx);
        }
    }

    pub fn render_macros(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        column(680.)
            .children(self.render_device_banner(&t, cx))
            .child(self.macro_library(&t, cx))
            .child(self.macro_editor(&t, cx))
    }

    fn macro_library(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut rows = Vec::new();
        for m in self.settings.macros.clone() {
            let id = m.id;
            let editing = self.draft.editing == Some(id);
            let bound = self.settings.buttons.iter().find(|b| b.macro_id == Some(id)).map(|b| button_label(b.button));
            let mm = m.clone();
            let edit = self.handler(cx, move |hub, (), w, cx| hub.edit_macro(&mm, w, cx));
            let del = self.handler(cx, move |hub, (), _w, cx| {
                hub.ask(
                    Confirm {
                        title: format!("Makro {id} silinsin mi?"),
                        body: "Makro faredeki hafızadan silinir ve bağlı olduğu tuş varsayılanına döner.".into(),
                        action_label: "Sil".into(),
                        danger: true,
                        action: Box::new(move |hub, _w, cx| {
                            if hub.draft.editing == Some(id) {
                                hub.new_macro(cx);
                            }
                            hub.write(Some(format!("Makro {id} silindi")), cx, move |s| s.delete_macro(id));
                        }),
                    },
                    cx,
                )
            });
            let name = if m.name.is_empty() { format!("Makro #{id}") } else { m.name.clone() };
            let preview: String = m.steps.iter().take(6).map(|s| keys::label(s.key)).collect::<Vec<_>>().join(" ");
            rows.push(
                div()
                    .id(SharedString::from(format!("m-{id}")))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .h(px(48.))
                    .px(px(16.))
                    .cursor_pointer()
                    .when(editing, |d| d.bg(alpha(t.accent, 0.1)))
                    .when(!editing, |d| d.hover(|s| s.bg(t.hover)))
                    .on_click(move |_, w, cx| edit((), w, cx))
                    .child(ui::tile("macro", tile::PINK, 26.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().text_size(px(13.)).text_color(t.text).child(name))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(t.text_2)
                                    .child(format!("#{id} · {} adım · {}", m.steps.len(), bound.unwrap_or("bağlı değil"))),
                            ),
                    )
                    .child(div().max_w(px(180.)).overflow_hidden().child(ui::mono(t, preview)))
                    .child(
                        div()
                            .id(SharedString::from(format!("m-del-{id}")))
                            .size(px(26.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.))
                            .hover(|s| s.bg(alpha(t.danger, 0.12)))
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                del((), w, cx)
                            })
                            .child(icon("trash", px(14.), t.text_3)),
                    )
                    .into_any_element(),
            );
        }
        if rows.is_empty() {
            rows.push(
                div()
                    .p(px(16.))
                    .text_size(px(12.5))
                    .text_color(t.text_2)
                    .child("Henüz makro yok. Aşağıdan klavyeyle kaydedin.")
                    .into_any_element(),
            );
        }
        let new = self.handler(cx, |hub, (), _w, cx| hub.new_macro(cx));
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().flex().items_center().gap(px(8.)).child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child("Kitaplık")).child(ui::count(t, self.settings.macros.len())))
                    .child(ui::button(t, "new-macro", Some("plus"), "Yeni makro", Variant::Secondary).on_click(move |_, w, cx| new((), w, cx))),
            )
            .child(ui::group(t, None, None, rows))
            .into_any_element()
    }

    fn macro_editor(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let d = &self.draft;
        let recording = d.recording;
        let slot_dec = self.handler(cx, |hub, (), _w, cx| {
            hub.draft.slot = if hub.draft.slot <= 1 { 32 } else { hub.draft.slot - 1 };
            cx.notify();
        });
        let slot_inc = self.handler(cx, |hub, (), _w, cx| {
            hub.draft.slot = if hub.draft.slot >= 32 { 1 } else { hub.draft.slot + 1 };
            cx.notify();
        });
        let rep_dec = self.handler(cx, |hub, (), _w, cx| {
            hub.draft.repeat = hub.draft.repeat.saturating_sub(1).max(1);
            cx.notify();
        });
        let rep_inc = self.handler(cx, |hub, (), _w, cx| {
            hub.draft.repeat = hub.draft.repeat.saturating_add(1).min(99);
            cx.notify();
        });
        let on_target = self.handler(cx, |hub, i: usize, _w, cx| {
            hub.draft.target = TARGETS[i];
            cx.notify();
        });
        let target_names: Vec<String> = ["Geri", "İleri", "Orta", "Sağ", "Sol"].iter().map(|s| s.to_string()).collect();
        let target_sel = TARGETS.iter().position(|b| *b == d.target);

        let settings_rows = vec![
            ui::row(t, "Ad", None, div().w(px(220.)).child(self.macro_name.clone())).into_any_element(),
            ui::row(t, "Hedef tuş", None, div().w(px(300.)).child(ui::segmented(t, "target", &target_names, target_sel, false, on_target)))
                .into_any_element(),
            ui::row(t, "Yuva", Some("Farenin hafızasındaki yer (1–32)".into()), stepper(t, "slot", format!("#{}", d.slot), slot_dec, slot_inc))
                .into_any_element(),
            ui::row(t, "Tekrar", None, stepper(t, "rep", format!("{}×", d.repeat), rep_dec, rep_inc)).into_any_element(),
        ];

        // Kayıt alanı
        let toggle_rec = self.handler(cx, |hub, (), w, cx| {
            hub.draft.recording = !hub.draft.recording;
            hub.draft.last_key = None;
            if hub.draft.recording {
                w.focus(&hub.rec_focus, cx);
            }
            cx.notify();
        });
        let mut caps = div().flex().flex_wrap().gap(px(5.)).flex_1().min_w_0();
        for s in d.steps.iter() {
            caps = caps.child(keycap(t, &keys::label(s.key)));
        }
        if d.steps.is_empty() {
            caps = caps.child(div().text_size(px(12.5)).text_color(t.text_2).child(if recording {
                "Kaydediliyor: klavyede tuşlara basın"
            } else {
                "Kayıt düğmesine basıp tuşlara basın; bekleme süreleri otomatik ölçülür"
            }));
        }
        let rec = div()
            .id("recorder")
            .track_focus(&self.rec_focus)
            .on_key_down(cx.listener(Self::on_record_key))
            .flex()
            .items_center()
            .gap(px(12.))
            .p(px(12.))
            .min_h(px(64.))
            .child(
                div()
                    .id("rec-btn")
                    .size(px(36.))
                    .flex_none()
                    .rounded_full()
                    .border_2()
                    .border_color(if recording { t.danger } else { t.fill_2 })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(move |_, w, cx| toggle_rec((), w, cx))
                    .child(if recording {
                        div()
                            .size(px(12.))
                            .rounded(px(3.))
                            .bg(t.danger)
                            .with_animation("rec", Animation::new(Duration::from_millis(1100)).repeat(), |d, x| {
                                d.opacity(0.4 + 0.6 * (1. - (x * 2. - 1.).abs()))
                            })
                            .into_any_element()
                    } else {
                        div().size(px(18.)).rounded_full().bg(t.danger).into_any_element()
                    }),
            )
            .child(caps);

        // Adım listesi
        let mut step_rows = vec![rec.into_any_element()];
        let n = d.steps.len();
        for (i, s) in d.steps.clone().iter().enumerate() {
            let dec = self.handler(cx, move |hub, (), _w, cx| {
                if let Some(s) = hub.draft.steps.get_mut(i) {
                    s.delay = s.delay.saturating_sub(10);
                }
                cx.notify();
            });
            let inc = self.handler(cx, move |hub, (), _w, cx| {
                if let Some(s) = hub.draft.steps.get_mut(i) {
                    s.delay = (s.delay + 10).min(10_000);
                }
                cx.notify();
            });
            let up = self.handler(cx, move |hub, (), _w, cx| {
                if i > 0 {
                    hub.draft.steps.swap(i, i - 1);
                }
                cx.notify();
            });
            let down = self.handler(cx, move |hub, (), _w, cx| {
                if i + 1 < hub.draft.steps.len() {
                    hub.draft.steps.swap(i, i + 1);
                }
                cx.notify();
            });
            let del = self.handler(cx, move |hub, (), _w, cx| {
                if i < hub.draft.steps.len() {
                    hub.draft.steps.remove(i);
                }
                cx.notify();
            });
            step_rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .h(px(38.))
                    .px(px(16.))
                    .child(div().w(px(22.)).font_family(MONO).text_size(px(11.)).text_color(t.text_3).child(format!("{}", i + 1)))
                    .child(div().w(px(110.)).child(keycap(t, &keys::label(s.key))))
                    .child(div().flex_1().text_size(px(12.)).text_color(t.text_2).child("sonra bekle"))
                    .child(stepper(t, format!("d-{i}"), format!("{} ms", s.delay), dec, inc))
                    .child(
                        div()
                            .flex()
                            .gap(px(2.))
                            .child(ui::icon_button(t, SharedString::from(format!("up-{i}")), "up").when(i == 0, |d| d.opacity(0.3)).on_click(move |_, w, cx| up((), w, cx)))
                            .child(
                                ui::icon_button(t, SharedString::from(format!("dn-{i}")), "down")
                                    .when(i + 1 == n, |d| d.opacity(0.3))
                                    .on_click(move |_, w, cx| down((), w, cx)),
                            )
                            .child(ui::icon_button(t, SharedString::from(format!("rm-{i}")), "x").on_click(move |_, w, cx| del((), w, cx))),
                    )
                    .into_any_element(),
            );
        }

        // Elle ekleme
        let common = keys::common();
        let ak = d.add_key.min(common.len() - 1);
        let prev = self.handler(cx, move |hub, (), _w, cx| {
            hub.draft.add_key = if ak == 0 { keys::common().len() - 1 } else { ak - 1 };
            cx.notify();
        });
        let next = self.handler(cx, move |hub, (), _w, cx| {
            hub.draft.add_key = (ak + 1) % keys::common().len();
            cx.notify();
        });
        let add = self.handler(cx, move |hub, (), _w, cx| {
            if hub.draft.steps.len() >= MAX_STEPS {
                return hub.toast("25 adım sınırına ulaşıldı", ToastKind::Info, cx);
            }
            hub.draft.steps.push(MacroStep { key: keys::common()[ak], delay: 50 });
            cx.notify();
        });
        step_rows.push(
            ui::row(
                t,
                "Elle tuş ekle",
                None,
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(stepper(t, "addkey", keys::label(common[ak]), prev, next))
                    .child(ui::button(t, "add-step", Some("plus"), "Ekle", Variant::Secondary).on_click(move |_, w, cx| add((), w, cx))),
            )
            .into_any_element(),
        );

        let ev = events(&d.steps);
        let clear = self.handler(cx, |hub, (), _w, cx| {
            hub.draft.steps.clear();
            hub.draft.recording = false;
            cx.notify();
        });
        let upload = self.handler(cx, |hub, (), _w, cx| hub.upload_draft(cx));
        let title = match d.editing {
            Some(id) => format!("Makro #{id} düzenleniyor"),
            None => "Yeni makro".to_string(),
        };

        div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(ui::group(t, Some(&title), None, settings_rows))
            .child(ui::group(
                t,
                Some("Adımlar"),
                Some(&format!("{n} / {MAX_STEPS} adım · {ev} / 50 olay. 127 ms'yi aşan her bekleme bir olay daha kullanır.")),
                step_rows,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(ui::button(t, "clear", Some("trash"), "Temizle", Variant::Secondary).on_click(move |_, w, cx| clear((), w, cx)))
                    .child(ui::button(t, "upload", Some("upload"), "Fareye yükle", Variant::Accent).on_click(move |_, w, cx| upload((), w, cx))),
            )
            .into_any_element()
    }
}

/// − değer + denetimi.
pub fn stepper(
    t: &Theme,
    id: impl Into<SharedString>,
    value: impl Into<SharedString>,
    dec: ui::Handler<()>,
    inc: ui::Handler<()>,
) -> impl IntoElement {
    let id: SharedString = id.into();
    let btn = |suffix: &str, ic: &str, f: ui::Handler<()>| {
        div()
            .id(SharedString::from(format!("{id}-{suffix}")))
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .cursor_pointer()
            .hover(|s| s.bg(t.fill_2))
            .on_click(move |_, w, cx| f((), w, cx))
            .child(icon(ic, px(12.), t.text_2))
    };
    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(7.))
        .bg(t.fill)
        .child(btn("dec", "minus", dec))
        .child(div().min_w(px(64.)).text_center().font_family(MONO).text_size(px(12.)).text_color(t.text).child(value.into()))
        .child(btn("inc", "plus", inc))
}

fn keycap(t: &Theme, label: &str) -> impl IntoElement {
    div()
        .flex_none()
        .min_w(px(24.))
        .h(px(24.))
        .px(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .bg(if t.is_dark() { gpui_kit::rgb(0x3a3a3c) } else { gpui_kit::rgb(0xffffff) })
        .border_1()
        .border_color(t.line)
        .border_b_2()
        .font_family(MONO)
        .text_size(px(11.5))
        .font_weight(FontWeight::BOLD)
        .text_color(t.text)
        .child(label.to_string())
}
