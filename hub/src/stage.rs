//! 3D fare sahnesi: Hawk'ın modelini arka planda yükler ve çizer, LED'i ayarlara göre canlandırır.
//!
//! Çizim (`mouse3d::render`) yalnızca bakış açısı veya boyut değişince yapılır; LED rengi,
//! yoğunluğu ve tuş vurgusu her karede `Frame::compose` ile hızlıca birleştirilir.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::{
    canvas, div, img, prelude::*, px, AnyElement, Bounds, Context, FontWeight, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, RenderImage, Rgba, SharedString, Window,
};
use hm220::{LedMode, Settings};
use mouse3d::{Frame, Model, Part, Style, Variant, View};

use crate::app::Hub;
use crate::icons::icon;
use crate::keys::from_device;
use crate::theme::{theme, Theme};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shot {
    /// Genel bakış: önden-sağdan 3/4.
    Hero,
    /// Tuş seçimi: arkadan ve yukarıdan.
    Top,
}

impl Shot {
    fn view(self) -> View {
        match self {
            Shot::Hero => View::HERO,
            Shot::Top => View { zoom: 1.04, ..View::TOP },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct FrameKey {
    variant: Variant,
    shot: Shot,
    w: u32,
    h: u32,
    dark: bool,
}

#[derive(Clone, PartialEq)]
struct ImageKey {
    frame: FrameKey,
    led: [u8; 3],
    level: u16,
    highlight: Option<(Part, [u8; 3])>,
}

pub enum ModelState {
    Loading,
    Ready(Arc<Model>),
    Failed(String),
}

pub struct Stage {
    pub variant: Variant,
    models: HashMap<Variant, ModelState>,
    frames: HashMap<FrameKey, Arc<Frame>>,
    pending: HashSet<FrameKey>,
    /// Yuva başına son birleştirilmiş görüntü (aynı LED durumu için yeniden kullanılır).
    images: HashMap<&'static str, (ImageKey, Arc<RenderImage>)>,
    /// Bir sonraki karede bırakılacak eski görüntüler.
    stale: Vec<Arc<RenderImage>>,
    started: Instant,
}

impl Stage {
    pub fn new(variant: Variant) -> Self {
        Stage {
            variant,
            models: HashMap::new(),
            frames: HashMap::new(),
            pending: HashSet::new(),
            images: HashMap::new(),
            stale: Vec::new(),
            started: Instant::now(),
        }
    }

    pub fn model_state(&self) -> Option<&ModelState> {
        self.models.get(&self.variant)
    }

    /// Animasyon saati (saniye).
    pub fn clock(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    #[cfg(feature = "shots")]
    pub fn set_clock(&mut self, secs: f32) {
        self.started = Instant::now() - std::time::Duration::from_secs_f32(secs);
    }

    #[cfg(feature = "shots")]
    pub fn pending(&self) -> bool {
        !self.pending.is_empty() || matches!(self.model_state(), None | Some(ModelState::Loading))
    }
}

/// LED'in o anki rengi ve parlaklığı (Hawk Hub'daki ışık saatiyle aynı mantık).
pub fn led_now(s: &Settings, t: f32) -> ([u8; 3], f32) {
    let stage = s.dpi_stage.clamp(1, 5) as usize - 1;
    let screen = from_device(s.dpi_colors.get(stage).unwrap_or(&s.led_color));
    let c = crate::theme::hex(&screen);
    let rgb = [(c.r * 255.) as u8, (c.g * 255.) as u8, (c.b * 255.) as u8];
    let level = 0.35 + 0.65 * (s.led_brightness.clamp(1, 8) as f32 - 1.) / 7.;
    let period = 1.4 + s.led_speed.min(5) as f32 * 0.7;
    match s.led_mode {
        LedMode::Off => (rgb, 0.0),
        LedMode::Static => (rgb, level),
        LedMode::Breathing => {
            let k = 0.5 - 0.5 * (t / period * std::f32::consts::TAU).cos();
            (rgb, level * (0.08 + 0.92 * k))
        }
        LedMode::Neon => {
            let h = (t / (period * 2.2)).fract();
            (hsv(h, 1.0, 1.0), level)
        }
    }
}

/// LED o an hareketli mi (sürekli yeniden çizim gerekir mi).
pub fn animated(s: &Settings) -> bool {
    matches!(s.led_mode, LedMode::Breathing | LedMode::Neon)
}

fn hsv(h: f32, s: f32, v: f32) -> [u8; 3] {
    let i = (h * 6.).floor();
    let f = h * 6. - i;
    let (p, q, t) = (v * (1. - s), v * (1. - f * s), v * (1. - (1. - f) * s));
    let (r, g, b) = match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [(r * 255.) as u8, (g * 255.) as u8, (b * 255.) as u8]
}

fn rgba8(c: Rgba) -> [u8; 3] {
    [(c.r * 255.) as u8, (c.g * 255.) as u8, (c.b * 255.) as u8]
}

/// Sahne öğesinin seçenekleri.
pub struct MouseOpts {
    pub slot: &'static str,
    pub shot: Shot,
    pub w: f32,
    pub h: f32,
    pub highlight: Option<(Part, Rgba)>,
    /// Tıklanabilir tuşlar: tıklanan ve üzerine gelinen parça.
    pub on_pick: Option<Rc<dyn Fn(Part, &mut Window, &mut gpui_kit::App)>>,
    pub on_hover: Option<Rc<dyn Fn(Part, &mut Window, &mut gpui_kit::App)>>,
}

impl Hub {
    /// Modeli (gerekirse indirip) arka planda yükler.
    fn ensure_model(&mut self, cx: &mut Context<Self>) {
        let v = self.stage.variant;
        if self.stage.models.contains_key(&v) {
            return;
        }
        self.stage.models.insert(v, ModelState::Loading);
        cx.spawn(async move |this, cx| {
            let r = cx.background_executor().spawn(async move { crate::models::load(v) }).await;
            let _ = this.update(cx, |hub, cx| {
                hub.stage.models.insert(
                    v,
                    match r {
                        Ok(m) => ModelState::Ready(Arc::new(m)),
                        Err(e) => ModelState::Failed(e),
                    },
                );
                cx.notify();
            });
        })
        .detach();
    }

    fn request_frame(&mut self, key: FrameKey, model: Arc<Model>, cx: &mut Context<Self>) {
        if self.stage.pending.contains(&key) {
            return;
        }
        self.stage.pending.insert(key);
        cx.spawn(async move |this, cx| {
            let frame = cx
                .background_executor()
                .spawn(async move {
                    let style = Style { shadow: if key.dark { 0.75 } else { 0.5 }, exposure: if key.dark { 1.05 } else { 1.0 } };
                    let ss = if key.w * key.h > 900_000 { 2 } else { 3 };
                    mouse3d::render(&model, key.shot.view(), style, key.w as usize, key.h as usize, ss)
                })
                .await;
            let _ = this.update(cx, |hub, cx| {
                hub.stage.pending.remove(&key);
                // Pencere boyutu değiştikçe biriken eski kareleri sınırla.
                if hub.stage.frames.len() >= 8 {
                    hub.stage.frames.clear();
                }
                hub.stage.frames.insert(key, Arc::new(frame));
                cx.notify();
            });
        })
        .detach();
    }

    /// 3D fare öğesi.
    pub fn mouse(&mut self, o: MouseOpts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let t = theme(cx);
        for old in self.stage.stale.drain(..) {
            let _ = window.drop_image(old);
        }
        self.ensure_model(cx);
        let model = match self.stage.model_state() {
            Some(ModelState::Ready(m)) => m.clone(),
            Some(ModelState::Failed(e)) => return placeholder(&t, o.w, o.h, "alert", "3D model yüklenemedi", Some(e.clone())),
            _ => {
                return placeholder(
                    &t,
                    o.w,
                    o.h,
                    "cube",
                    "Hawk'ın 3D modeli indiriliyor",
                    Some("Yalnızca ilk açılışta, yaklaşık 1,7 MB".into()),
                )
            }
        };

        let scale = window.scale_factor();
        let key = FrameKey {
            variant: self.stage.variant,
            shot: o.shot,
            w: (o.w * scale).round() as u32,
            h: (o.h * scale).round() as u32,
            dark: t.is_dark(),
        };
        let frame = match self.stage.frames.get(&key) {
            Some(f) => f.clone(),
            None => {
                self.request_frame(key, model, cx);
                // Yeni boyut çizilirken eski boyut büyütülerek gösterilir.
                match self
                    .stage
                    .frames
                    .iter()
                    .find(|(k, _)| k.shot == key.shot && k.variant == key.variant && k.dark == key.dark)
                {
                    Some((_, f)) => f.clone(),
                    None => return placeholder(&t, o.w, o.h, "cube", "Çiziliyor", None),
                }
            }
        };

        let (led, level) = led_now(&self.settings, self.stage.clock());
        let hl = o.highlight.map(|(p, c)| (p, rgba8(c)));
        let ikey = ImageKey { frame: key, led, level: (level * 400.).round() as u16, highlight: hl };
        let image = match self.stage.images.get(o.slot) {
            Some((k, im)) if *k == ikey => im.clone(),
            _ => {
                let mut px = frame.compose(led, level, hl);
                // GPUI görüntüleri BGRA bekler.
                for p in px.chunks_exact_mut(4) {
                    p.swap(0, 2);
                }
                let buf = image::RgbaImage::from_raw(frame.width as u32, frame.height as u32, px).expect("boyut tutarlı");
                let im = Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(buf)]));
                if let Some((_, old)) = self.stage.images.insert(o.slot, (ikey, im.clone())) {
                    self.stage.stale.push(old);
                }
                im
            }
        };

        let bounds: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
        let part_at = {
            let bounds = bounds.clone();
            let frame = frame.clone();
            move |x: Pixels, y: Pixels| {
                let b = bounds.get();
                let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
                if bw <= 0. || bh <= 0. {
                    return Part::None;
                }
                let u = (f32::from(x) - f32::from(b.origin.x)) / bw;
                let v = (f32::from(y) - f32::from(b.origin.y)) / bh;
                if !(0. ..1.).contains(&u) || !(0. ..1.).contains(&v) {
                    return Part::None;
                }
                frame.part_at((u * frame.width as f32) as usize, (v * frame.height as f32) as usize)
            }
        };

        let interactive = o.on_pick.is_some();
        let pick = o.on_pick.clone();
        let hover = o.on_hover.clone();
        let part_at2 = part_at.clone();
        div()
            .id(SharedString::from(format!("stage-{}", o.slot)))
            .relative()
            .w(px(o.w))
            .h(px(o.h))
            .flex_none()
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
            .child(img(image).absolute().top_0().left_0().w(px(o.w)).h(px(o.h)))
            .when(interactive, |d| {
                d.on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                    let p = part_at(e.position.x, e.position.y);
                    if let Some(f) = &pick {
                        f(p, w, cx);
                    }
                })
                .on_mouse_move(move |e: &MouseMoveEvent, w, cx| {
                    let p = part_at2(e.position.x, e.position.y);
                    if let Some(f) = &hover {
                        f(p, w, cx);
                    }
                })
            })
            .into_any_element()
    }
}

fn placeholder(t: &Theme, w: f32, h: f32, ic: &str, title: &str, sub: Option<String>) -> AnyElement {
    div()
        .w(px(w))
        .h(px(h))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .child(icon(ic, px(28.), t.text_3))
        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(t.text_2).child(title.to_string()))
        .when_some(sub, |d, s| d.child(div().max_w(px(w * 0.8)).text_size(px(11.5)).text_color(t.text_3).child(s)))
        .into_any_element()
}
