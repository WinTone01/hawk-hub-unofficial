//! Tuşlar: 3D fareden tuş seçimi ve fonksiyon/makro atama.

use gpui_kit::{div, prelude::*, px, Context, FontWeight, SharedString, Window};
use hm220::{Button, Report, FUNCTIONS, MACRO_CODE};
use mouse3d::Part;

use crate::app::{Confirm, Hub, Page};
use crate::icons::icon;
use crate::theme::{alpha, theme};
use crate::ui;

pub fn button_label(b: Button) -> &'static str {
    match b {
        Button::Left => "Sol tuş",
        Button::Right => "Sağ tuş",
        Button::Middle => "Orta tuş (tekerlek)",
        Button::Back => "Geri (yan tuş)",
        Button::Forward => "İleri (yan tuş)",
    }
}

pub fn part_button(p: Part) -> Option<Button> {
    Some(match p {
        Part::Left => Button::Left,
        Part::Right => Button::Right,
        Part::Wheel => Button::Middle,
        Part::Back => Button::Back,
        Part::Forward => Button::Forward,
        _ => return None,
    })
}

pub fn button_part(b: Button) -> Part {
    match b {
        Button::Left => Part::Left,
        Button::Right => Part::Right,
        Button::Middle => Part::Wheel,
        Button::Back => Part::Back,
        Button::Forward => Part::Forward,
    }
}

const GROUPS: &[&str] = &["Temel", "DPI", "Kaydırma", "Medya", "Uygulama", "Özel"];

impl Hub {
    /// Tuşun şu anki atamasının adı.
    pub fn binding_label(&self, b: Button) -> String {
        let Some(bs) = self.settings.buttons.iter().find(|x| x.button == b) else { return "—".into() };
        if bs.code == MACRO_CODE {
            if let Some(m) = bs.macro_id.and_then(|id| self.settings.macros.iter().find(|m| m.id == id)) {
                return format!("Makro: {}", if m.name.is_empty() { format!("#{}", m.id) } else { m.name.clone() });
            }
            return "Makro".into();
        }
        FUNCTIONS.iter().find(|f| f.code == bs.code).map_or_else(|| format!("Kod {}", bs.code), |f| f.label.to_string())
    }

    fn assign(&mut self, button: Button, code: u8, label: &'static str, cx: &mut Context<Self>) {
        let left_elsewhere = self.settings.buttons.iter().any(|b| b.button != Button::Left && b.code == 2);
        let run = move |hub: &mut Hub, cx: &mut Context<Hub>| {
            hub.write(Some(format!("{} → {}", button_label(button), label)), cx, move |s| {
                s.cfg.set_button(button, code)?;
                s.push(Report::Remap)
            });
        };
        if button == Button::Left && code != 2 && !left_elsewhere {
            self.ask(
                Confirm {
                    title: "Sol tık değiştirilsin mi?".into(),
                    body: "Başka hiçbir tuş sol tık değilken sol tuşu değiştirmek fareyi kullanılmaz hale getirebilir.".into(),
                    action_label: "Değiştir".into(),
                    danger: true,
                    action: Box::new(move |hub, _w, cx| run(hub, cx)),
                },
                cx,
            );
        } else {
            run(self, cx);
        }
    }

    pub fn render_buttons(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let sel = self.sel_button;

        // Tuş listesi
        let mut rows = Vec::new();
        for b in Button::ALL {
            let active = b == sel;
            let pick = self.handler(cx, move |hub, (), _w, cx| {
                hub.sel_button = b;
                cx.notify();
            });
            rows.push(
                div()
                    .id(SharedString::from(format!("btn-{b:?}")))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .h(px(44.))
                    .px(px(16.))
                    .cursor_pointer()
                    .when(active, |d| d.bg(t.selection))
                    .when(!active, |d| d.hover(|s| s.bg(t.hover)))
                    .on_click(move |_, w, cx| pick((), w, cx))
                    .child(div().size(px(8.)).rounded_full().bg(if active { t.accent } else { t.fill_2 }))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.5))
                            .text_color(t.text)
                            .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child(button_label(b)),
                    )
                    .child(div().text_size(px(12.5)).text_color(if active { t.accent } else { t.text_2 }).child(self.binding_label(b)))
                    .into_any_element(),
            );
        }

        // Fonksiyonlar: grup başına çipler.
        let current = self.settings.buttons.iter().find(|x| x.button == sel).map(|x| (x.code, x.macro_id));
        let q = self.fn_search.read(cx).text().trim().to_lowercase();
        let mut groups = div().flex().flex_col().gap(px(16.));
        let group = |title: &str, chips: Vec<gpui_kit::AnyElement>| {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(t.text_2).child(title.to_string()))
                .child(div().flex().flex_wrap().gap(px(6.)).children(chips))
        };
        for g in GROUPS {
            let mut chips = Vec::new();
            for f in FUNCTIONS.iter().filter(|f| f.group == *g) {
                if !q.is_empty() && !f.label.to_lowercase().contains(&q) {
                    continue;
                }
                let on = current.map(|c| c.0) == Some(f.code);
                let (code, label) = (f.code, f.label);
                let assign = self.handler(cx, move |hub, (), _w, cx| hub.assign(hub.sel_button, code, label, cx));
                chips.push(
                    ui::chip(&t, SharedString::from(format!("fn-{}", f.id)), f.label, on)
                        .on_click(move |_, w, cx| assign((), w, cx))
                        .into_any_element(),
                );
            }
            if !chips.is_empty() {
                groups = groups.child(group(g, chips));
            }
        }

        // Makrolar
        let mut macros = Vec::new();
        for m in self.settings.macros.clone() {
            let name = if m.name.is_empty() { format!("Makro #{}", m.id) } else { m.name.clone() };
            if !q.is_empty() && !name.to_lowercase().contains(&q) {
                continue;
            }
            let on = current == Some((MACRO_CODE, Some(m.id)));
            let def = m.clone();
            let label = name.clone();
            let bind = self.handler(cx, move |hub, (), _w, cx| {
                let b = hub.sel_button;
                let def = def.clone();
                let msg = format!("{} → {}", button_label(b), label);
                hub.write(Some(msg), cx, move |s| s.upload_macro(b, def));
            });
            macros.push(
                ui::chip(&t, SharedString::from(format!("mac-{}", m.id)), name, on)
                    .child(div().text_size(px(11.)).text_color(t.text_3).child(format!("{} adım", m.steps.len())))
                    .on_click(move |_, w, cx| bind((), w, cx))
                    .into_any_element(),
            );
        }
        let go_macros = self.handler(cx, |hub, (), _w, cx| hub.go(Page::Macros, cx));
        macros.push(
            div()
                .id("go-macros")
                .h(px(30.))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(7.))
                .border_1()
                .border_color(alpha(t.accent, 0.4))
                .text_size(px(12.5))
                .text_color(t.accent)
                .cursor_pointer()
                .hover(|s| s.bg(t.selection))
                .on_click(move |_, w, cx| go_macros((), w, cx))
                .child(icon("plus", px(13.), t.accent))
                .child("Yeni makro kaydet")
                .into_any_element(),
        );
        groups = groups.child(group("Makrolar", macros));

        let assign_card = ui::card(&t)
            .p(px(16.))
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(button_label(sel)))
                            .child(div().text_size(px(12.)).text_color(t.text_2).child(format!("Şu an: {}", self.binding_label(sel)))),
                    )
                    .child(
                        div()
                            .w(px(200.))
                            .relative()
                            .child(self.fn_search.clone())
                            .child(div().absolute().right(px(9.)).top(px(9.)).child(icon("search", px(14.), t.text_3))),
                    ),
            )
            .child(div().h(px(1.)).bg(t.separator))
            .child(groups);

        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(ui::group(&t, Some("Tuşlar"), None, rows))
            .child(assign_card)
    }
}
