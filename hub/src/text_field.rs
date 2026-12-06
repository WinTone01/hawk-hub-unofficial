//! Tek satırlık metin kutusu: odak, imleç, yapıştırma ve tümünü seçme.

use gpui_kit::{
    div, prelude::*, px, App, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    SharedString, Window,
};

use crate::theme::{theme, MONO, SANS};

pub enum FieldEvent {
    Changed,
    Submit,
    Blur,
}

pub struct TextField {
    focus: FocusHandle,
    text: String,
    /// İmlecin bayt konumu.
    cursor: usize,
    /// Tümü seçili: yazılan ilk karakter metnin yerine geçer.
    all: bool,
    placeholder: SharedString,
    accept: fn(char) -> bool,
    max_chars: usize,
    mono: bool,
    pub suffix: Option<SharedString>,
}

impl EventEmitter<FieldEvent> for TextField {}

impl Focusable for TextField {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextField {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, placeholder: &str) -> Self {
        let focus = cx.focus_handle();
        cx.on_blur(&focus, window, |this, _w, cx| {
            this.all = false;
            cx.emit(FieldEvent::Blur);
            cx.notify();
        })
        .detach();
        cx.on_focus(&focus, window, |this, _w, cx| {
            this.all = !this.text.is_empty();
            this.cursor = this.text.len();
            cx.notify();
        })
        .detach();
        TextField {
            focus,
            text: String::new(),
            cursor: 0,
            all: false,
            placeholder: placeholder.to_string().into(),
            accept: |c| !c.is_control(),
            max_chars: 64,
            mono: false,
            suffix: None,
        }
    }

    /// Yalnızca rakam kabul eden, eşit aralıklı yazı tipli kutu.
    pub fn numeric(mut self, max_chars: usize) -> Self {
        self.accept = |c| c.is_ascii_digit();
        self.max_chars = max_chars;
        self.mono = true;
        self
    }

    pub fn hex(mut self) -> Self {
        self.accept = |c| c.is_ascii_hexdigit() || c == '#';
        self.max_chars = 7;
        self.mono = true;
        self
    }

    pub fn max_chars(mut self, n: usize) -> Self {
        self.max_chars = n;
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Metni dışarıdan değiştirir (odaktayken kullanıcının yazdığını ezmez).
    pub fn set_text(&mut self, text: impl Into<String>, window: &Window, cx: &mut Context<Self>) {
        if self.focus.is_focused(window) {
            return;
        }
        let text = text.into();
        if text != self.text {
            self.text = text;
            self.cursor = self.text.len();
            cx.notify();
        }
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.text.clear();
        self.cursor = 0;
        self.all = false;
        cx.notify();
    }

    fn insert(&mut self, s: &str, cx: &mut Context<Self>) {
        if self.all {
            self.text.clear();
            self.cursor = 0;
            self.all = false;
        }
        for c in s.chars() {
            if (self.accept)(c) && self.text.chars().count() < self.max_chars {
                self.text.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
        }
        cx.emit(FieldEvent::Changed);
    }

    fn prev(&self) -> usize {
        self.text[..self.cursor].char_indices().last().map_or(0, |(i, _)| i)
    }

    fn next(&self) -> usize {
        self.text[self.cursor..].chars().next().map_or(self.cursor, |c| self.cursor + c.len_utf8())
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        let ctrl = k.modifiers.control || k.modifiers.platform;
        cx.stop_propagation();
        match k.key.as_str() {
            "enter" => {
                cx.emit(FieldEvent::Submit);
                window.blur(cx);
            }
            "escape" => window.blur(cx),
            "backspace" => {
                if self.all {
                    self.text.clear();
                    self.cursor = 0;
                    self.all = false;
                } else if self.cursor > 0 {
                    let p = self.prev();
                    self.text.replace_range(p..self.cursor, "");
                    self.cursor = p;
                }
                cx.emit(FieldEvent::Changed);
            }
            "delete" => {
                if self.all {
                    self.text.clear();
                    self.cursor = 0;
                    self.all = false;
                } else if self.cursor < self.text.len() {
                    let n = self.next();
                    self.text.replace_range(self.cursor..n, "");
                }
                cx.emit(FieldEvent::Changed);
            }
            "left" => {
                self.all = false;
                self.cursor = self.prev();
            }
            "right" => {
                self.all = false;
                self.cursor = self.next();
            }
            "home" => {
                self.all = false;
                self.cursor = 0;
            }
            "end" => {
                self.all = false;
                self.cursor = self.text.len();
            }
            "a" if ctrl => self.all = !self.text.is_empty(),
            "c" if ctrl => cx.write_to_clipboard(ClipboardItem::new_string(self.text.clone())),
            "v" if ctrl => {
                if let Some(s) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.insert(s.trim(), cx);
                }
            }
            _ => {
                if !ctrl && !k.modifiers.alt {
                    if let Some(ch) = &k.key_char {
                        let ch = ch.clone();
                        self.insert(&ch, cx);
                    }
                }
            }
        }
        cx.notify();
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let focused = self.focus.is_focused(window);
        let empty = self.text.is_empty();
        let (before, after) = self.text.split_at(self.cursor);
        let caret = div().w(px(1.5)).h(px(15.)).bg(t.accent).flex_none();
        let font = if self.mono { MONO } else { SANS };

        let body = if empty && !focused {
            div().text_color(t.text_3).child(self.placeholder.clone())
        } else if self.all && focused {
            div().flex().items_center().child(
                div().rounded(px(3.)).bg(crate::theme::alpha(t.accent, 0.3)).text_color(t.text).child(self.text.clone()),
            )
        } else {
            div()
                .flex()
                .items_center()
                .text_color(t.text)
                .child(before.to_string())
                .when(focused, |d| d.child(caret))
                .child(after.to_string())
        };

        div()
            .id("field")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.focus, cx);
                    cx.notify();
                }),
            )
            .cursor_text()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .h(px(32.))
            .px(px(9.))
            .rounded(px(6.))
            .bg(t.fill)
            .border_1()
            .border_color(if focused { t.accent } else { t.fill_2 })
            .when(focused, |d| d.shadow(vec![gpui_kit::BoxShadow {
                color: crate::theme::alpha(t.accent, 0.35).into(),
                offset: gpui_kit::point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(3.),
                inset: false,
            }]))
            .font_family(font)
            .text_size(px(13.))
            .overflow_hidden()
            .child(body)
            .when_some(self.suffix.clone(), |d, s| {
                d.child(div().flex_none().text_size(px(11.)).font_family(SANS).text_color(t.text_3).child(s))
            })
    }
}
