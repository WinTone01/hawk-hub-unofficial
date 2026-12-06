//! Bileşenler: ince kenarlı kartlar, çip seçiciler, anahtar, kaydırıcı ve düğmeler.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{
    canvas, div, point, prelude::*, px, relative, rgb, AnyElement, App, Bounds, BoxShadow, Div, ElementId,
    FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Rgba, SharedString, Stateful, Window,
};

use crate::icons::icon;
use crate::theme::{alpha, Theme, MONO};

/// Bileşen olay işleyicisi: değer + pencere.
pub type Handler<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

pub fn shadow(t: &Theme, y: f32, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow { color: t.shadow, offset: point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(0.), inset: false }]
}

/// Renk tonlu, yuvarlak köşeli simge kutusu.
pub fn tile(name: &str, color: u32, size: f32) -> Div {
    let c = rgb(color);
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(size * 0.24))
        .bg(alpha(c, 0.14))
        .border_1()
        .border_color(alpha(c, 0.22))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(name, px(size * 0.55), c))
}

/// Boş kart yüzeyi.
pub fn card(t: &Theme) -> Div {
    div().flex().flex_col().rounded(px(10.)).bg(t.group).border_1().border_color(t.line)
}

/// Başlığı içinde olan kart: başlık, satırlar ve dipnot.
pub fn group(t: &Theme, title: Option<&str>, footer: Option<&str>, rows: Vec<AnyElement>) -> Div {
    let n = rows.len();
    let mut body = div().flex().flex_col();
    for (i, r) in rows.into_iter().enumerate() {
        body = body.child(r);
        if i + 1 < n {
            body = body.child(div().h(px(1.)).mx(px(16.)).bg(t.separator));
        }
    }
    card(t)
        .overflow_hidden()
        .when_some(title, |d, s| {
            d.child(div().px(px(16.)).pt(px(14.)).pb(px(4.)).text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(s.to_string()))
        })
        .child(body)
        .when_some(footer, |d, s| d.child(div().px(px(16.)).pt(px(2.)).pb(px(14.)).text_size(px(12.)).text_color(t.text_2).child(s.to_string())))
}

/// Kart başlığı ve içerik (çipler, kaydırıcılar) için serbest kart.
pub fn section(t: &Theme, title: &str, content: impl IntoElement) -> Div {
    card(t)
        .p(px(16.))
        .gap(px(12.))
        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(title.to_string()))
        .child(content)
}

/// Satır: başlık, alt başlık ve sağda denetim.
pub fn row(t: &Theme, title: impl Into<SharedString>, subtitle: Option<String>, trailing: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .min_h(px(48.))
        .px(px(16.))
        .py(px(10.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(div().text_size(px(13.5)).text_color(t.text).child(title.into()))
                .when_some(subtitle, |d, s| d.child(div().text_size(px(12.)).text_color(t.text_2).child(s))),
        )
        .child(trailing)
}

/// Sağda gri değer metni.
pub fn value(t: &Theme, text: impl Into<SharedString>) -> Div {
    div().text_size(px(13.)).text_color(t.text_2).child(text.into())
}

pub fn mono(t: &Theme, text: impl Into<SharedString>) -> Div {
    div().font_family(MONO).text_size(px(12.)).text_color(t.text_2).child(text.into())
}

/// Anahtar: açıkken mor iz, kapalıyken kenarlı koyu iz.
pub fn switch(t: &Theme, id: impl Into<ElementId>, on: bool, disabled: bool, f: Handler<bool>) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(38.))
        .h(px(22.))
        .flex_none()
        .rounded_full()
        .p(px(3.))
        .flex()
        .items_center()
        .when(on, |d| d.justify_end().bg(t.accent).border_1().border_color(t.accent))
        .when(!on, |d| d.bg(t.fill).border_1().border_color(t.fill_2))
        .when(disabled, |d| d.opacity(0.45))
        .when(!disabled, |d| d.cursor_pointer().on_click(move |_, w, cx| f(!on, w, cx)))
        .child(div().size(px(14.)).rounded_full().bg(if on { t.on_accent } else { t.text_2 }))
}

/// Çip seçici: seçili çip mor tonlu.
pub fn segmented(
    t: &Theme,
    id: &str,
    options: &[String],
    selected: Option<usize>,
    disabled: bool,
    f: Handler<usize>,
) -> Div {
    let mut d = div()
        .flex()
        .flex_wrap()
        .p(px(3.))
        .gap(px(2.))
        .rounded(px(8.))
        .bg(t.fill)
        .border_1()
        .border_color(t.line)
        .when(disabled, |d| d.opacity(0.45));
    for (i, o) in options.iter().enumerate() {
        let sel = selected == Some(i);
        let f = f.clone();
        d = d.child(
            div()
                .id(SharedString::from(format!("{id}-{i}")))
                .h(px(28.))
                .px(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .border_1()
                .border_color(alpha(t.accent, 0.))
                .text_size(px(13.))
                .font_weight(if sel { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                .text_color(if sel { t.text } else { t.text_2 })
                .when(sel, |d| d.bg(t.selection).border_1().border_color(alpha(t.accent, 0.55)))
                .when(!sel && !disabled, |d| d.cursor_pointer().hover(|s| s.text_color(t.text).bg(t.hover)))
                .when(!disabled, |d| d.on_click(move |_, w, cx| f(i, w, cx)))
                .child(o.clone()),
        );
    }
    d
}

/// Tek çip (fonksiyon listeleri gibi uzun seçimler için).
pub fn chip(t: &Theme, id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.))
        .px(px(12.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(7.))
        .border_1()
        .text_size(px(12.5))
        .cursor_pointer()
        .when(selected, |d| d.bg(t.selection).border_color(alpha(t.accent, 0.5)).text_color(t.text).font_weight(FontWeight::SEMIBOLD))
        .when(!selected, |d| d.bg(t.fill).border_color(t.line).text_color(t.text_2).hover(|s| s.text_color(t.text).border_color(t.fill_2)))
        .child(label.into())
}

/// Kademeli kaydırıcı: `steps` konum (0..steps-1); tıklanır ve sürüklenir.
pub fn slider(t: &Theme, id: impl Into<ElementId>, value: usize, steps: usize, disabled: bool, f: Handler<usize>) -> Stateful<Div> {
    let steps = steps.max(2);
    let frac = value.min(steps - 1) as f32 / (steps - 1) as f32;
    let bounds: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
    let pick = {
        let bounds = bounds.clone();
        move |x: Pixels| {
            let b = bounds.get();
            let w = f32::from(b.size.width).max(1.);
            let rel = ((f32::from(x) - f32::from(b.origin.x)) / w).clamp(0., 1.);
            (rel * (steps - 1) as f32).round() as usize
        }
    };
    let pick2 = pick.clone();
    let f2 = f.clone();
    let last = Rc::new(Cell::new(value));
    let last2 = last.clone();
    let knob = if t.is_dark() { rgb(0xe8e8ea) } else { rgb(0xffffff) };
    div()
        .id(id)
        .relative()
        .h(px(22.))
        .w_full()
        .min_w(px(120.))
        .when(disabled, |d| d.opacity(0.4))
        .child(
            canvas(
                {
                    let bounds = bounds.clone();
                    move |b, _, _| bounds.set(b)
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(div().absolute().left_0().right_0().top(px(9.)).h(px(4.)).rounded_full().bg(t.fill_2))
        .child(div().absolute().left_0().top(px(9.)).h(px(4.)).w(relative(frac)).rounded_full().bg(t.accent))
        .child(
            div()
                .absolute()
                .top(px(3.))
                .left(relative(frac))
                .ml(px(-8.))
                .size(px(16.))
                .rounded_full()
                .bg(knob)
                .border_1()
                .border_color(if t.is_dark() { alpha(knob, 0.) } else { t.fill_2 })
                .shadow(vec![BoxShadow {
                    color: gpui_kit::hsla(0., 0., 0., 0.4),
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(3.),
                    spread_radius: px(0.),
                    inset: false,
                }]),
        )
        .when(!disabled, |d| {
            d.cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                    let v = pick(e.position.x);
                    last.set(v);
                    f(v, w, cx);
                })
                .on_mouse_move(move |e: &MouseMoveEvent, w, cx| {
                    if e.pressed_button == Some(MouseButton::Left) {
                        let v = pick2(e.position.x);
                        if v != last2.get() {
                            last2.set(v);
                            f2(v, w, cx);
                        }
                    }
                })
        })
}

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    /// Beyaz (açık temada siyah) ana düğme.
    Primary,
    Secondary,
    /// Mor tonlu düğme.
    Accent,
    Danger,
}

pub fn button(t: &Theme, id: impl Into<ElementId>, ic: Option<&str>, label: &str, v: Variant) -> Stateful<Div> {
    let (bg, fg, border) = match v {
        Variant::Primary => (t.primary, t.on_primary, t.primary),
        Variant::Secondary => (t.fill, t.text, t.fill_2),
        Variant::Accent => (t.selection, t.text, alpha(t.accent, 0.45)),
        Variant::Danger => (alpha(t.danger, 0.1), t.danger, alpha(t.danger, 0.35)),
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .h(px(32.))
        .px(px(14.))
        .rounded(px(6.))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .cursor_pointer()
        .hover(|s| s.opacity(0.88))
        .when_some(ic, |d, i| d.child(icon(i, px(14.), fg)))
        .child(label.to_string())
}

/// Yalnızca ikonlu, zeminsiz düğme.
pub fn icon_button(t: &Theme, id: impl Into<ElementId>, ic: &str) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(30.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .cursor_pointer()
        .hover(|s| s.bg(t.hover))
        .child(icon(ic, px(16.), t.text_2))
}

/// Kenarlı kare − / + düğmesi.
pub fn step_button(t: &Theme, id: impl Into<ElementId>, ic: &str) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(30.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(t.fill)
        .border_1()
        .border_color(t.fill_2)
        .cursor_pointer()
        .hover(|s| s.bg(t.fill_2))
        .child(icon(ic, px(14.), t.text))
}

pub fn badge(text: impl Into<SharedString>, fg: Rgba, bg: Rgba) -> Div {
    div()
        .flex_none()
        .px(px(7.))
        .py(px(1.))
        .rounded(px(5.))
        .bg(bg)
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(text.into())
}

/// Durum etiketi: renkli nokta ve yazı ("Bağlı" gibi).
pub fn pill(text: impl Into<SharedString>, c: Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .h(px(24.))
        .px(px(9.))
        .rounded(px(6.))
        .bg(alpha(c, 0.12))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c)
        .child(div().size(px(6.)).rounded_full().bg(c))
        .child(text.into())
}

/// Kenarlı küçük sayı etiketi (bölüm başlıklarında).
pub fn count(t: &Theme, n: usize) -> Div {
    div()
        .flex_none()
        .min_w(px(20.))
        .h(px(20.))
        .px(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .bg(t.fill)
        .border_1()
        .border_color(t.line)
        .text_size(px(11.))
        .text_color(t.text_2)
        .child(n.to_string())
}

/// Seçili öğe için onay işareti.
pub fn check(t: &Theme, on: bool) -> AnyElement {
    if on {
        icon("check", px(15.), t.accent).into_any_element()
    } else {
        div().size(px(15.)).into_any_element()
    }
}

/// Satır sonunda ilerleme oku.
pub fn chevron(t: &Theme) -> AnyElement {
    icon("chevron", px(14.), t.text_3).into_any_element()
}

/// Renk noktası (LED renk seçimi gibi).
pub fn swatch(t: &Theme, id: impl Into<ElementId>, c: Rgba, selected: bool, f: Handler<()>) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(28.))
        .flex_none()
        .rounded(px(7.))
        .p(px(3.))
        .border_1()
        .border_color(if selected { t.accent } else { t.line })
        .bg(if selected { t.selection } else { t.fill })
        .cursor_pointer()
        .on_click(move |_, w, cx| f((), w, cx))
        .child(div().size_full().rounded(px(4.)).bg(c))
}

/// Yolu ev dizini kısaltmasıyla gösterir (~/…).
pub fn tilde(p: &std::path::Path) -> String {
    let s = p.display().to_string();
    match std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        Ok(h) if !h.is_empty() && s.starts_with(&h) => format!("~{}", &s[h.len()..]),
        _ => s,
    }
}
