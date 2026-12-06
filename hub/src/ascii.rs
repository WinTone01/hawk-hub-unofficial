//! İçerik alanının sağ üstünden yayılan, hareketsiz ASCII doku.
//!
//! Her satır, saydamlığı farklı birkaç metin parçasına bölünür; böylece doku köşeden uzaklaştıkça hem
//! seyrekleşir hem de soluklaşır. Satırlar yalnızca ızgara boyutu değişince yeniden üretilir.

use gpui_kit::{div, prelude::*, px, AnyElement, SharedString};

use crate::theme::{alpha, Theme, MONO};

/// Yoğunluk sırasına göre karakterler.
const RAMP: &[u8] = b" .,:;-=+*x%#";
const FONT: f32 = 11.;
const CELL_W: f32 = FONT * 0.6;
const CELL_H: f32 = FONT * 1.2;
/// Bir satırdaki saydamlık bantları.
const BANDS: usize = 5;

pub struct Row {
    pub bands: Vec<(SharedString, f32)>,
}

pub struct Field {
    pub dims: (usize, usize),
    pub rows: Vec<Row>,
}

fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 65535.
}

fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let s = |t: f32| t * t * (3. - 2. * t);
    let (sx, sy) = (s(fx), s(fy));
    let a = hash(xi, yi) + (hash(xi + 1, yi) - hash(xi, yi)) * sx;
    let b = hash(xi, yi + 1) + (hash(xi + 1, yi + 1) - hash(xi, yi + 1)) * sx;
    a + (b - a) * sy
}

fn clouds(x: f32, y: f32) -> f32 {
    noise(x, y) * 0.6 + noise(x * 2.1 + 9., y * 2.1 - 4.) * 0.28 + noise(x * 4.3 - 2., y * 4.3 + 7.) * 0.12
}

/// Sağ üst köşeden uzaklığa göre 0..1 yoğunluk.
fn reach(u: f32, v: f32) -> f32 {
    let d = ((1. - u).powi(2) * 1.1 + v * v * 0.9).sqrt();
    let s = (1. - d / 0.85).clamp(0., 1.);
    s * s * (3. - 2. * s)
}

impl Field {
    pub fn new(cols: usize, rows: usize) -> Self {
        let last = (RAMP.len() - 1) as f32;
        let mut out = Vec::with_capacity(rows);
        for y in 0..rows {
            let v = (y as f32 + 0.5) / rows as f32;
            let mut line = String::with_capacity(cols);
            for x in 0..cols {
                let u = (x as f32 + 0.5) / cols as f32;
                let c = clouds(x as f32 * 0.055 + 31., y as f32 * 0.12 + 17.);
                let t = (reach(u, v) * (0.25 + 1.3 * c)).clamp(0., 1.).powf(1.3);
                let jitter = (hash(x as i32 * 7 + 3, y as i32 * 13 + 1) - 0.5) * 0.9;
                let i = (t * last + jitter).round().clamp(0., last) as usize;
                line.push(RAMP[i] as char);
            }
            let mut bands = Vec::with_capacity(BANDS);
            let per = cols.div_ceil(BANDS).max(1);
            for b in 0..BANDS {
                let (from, to) = (b * per, ((b + 1) * per).min(cols));
                if from >= to {
                    break;
                }
                let u = (from + to) as f32 * 0.5 / cols as f32;
                bands.push((SharedString::from(line[from..to].to_string()), reach(u, v).sqrt()));
            }
            out.push(Row { bands });
        }
        Field { dims: (cols, rows), rows: out }
    }

    /// Alan boyutu için gereken ızgara.
    pub fn dims_for(w: f32, h: f32) -> (usize, usize) {
        ((w / CELL_W).ceil() as usize + 2, (h / CELL_H).ceil() as usize + 1)
    }

    pub fn render(&self, t: &Theme) -> AnyElement {
        let strength = if t.is_dark() { 0.085 } else { 0.07 };
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .font_family(MONO)
            .text_size(px(FONT))
            .line_height(px(CELL_H))
            .flex()
            .flex_col()
            .children(self.rows.iter().map(|r| {
                div().flex().flex_none().whitespace_nowrap().children(
                    r.bands.iter().map(|(s, a)| div().flex_none().text_color(alpha(t.ink, strength * a)).child(s.clone())),
                )
            }))
            .into_any_element()
    }
}
