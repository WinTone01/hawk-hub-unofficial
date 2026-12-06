//! Hawk HM220'nin 3D görünümü.
//!
//! Hawk'ın resmî GLB modeli (Hawk Hub'ın sitesinden indirilir, depoda yoktur) CPU'da
//! rasterleştirilir; GPU gerekmez. Çıktı katmanlıdır:
//! - `base`: LED kapalıyken fare ve yere düşen gölge,
//! - `led`: tekerlek LED'inin her piksele kattığı ışık (renksiz),
//! - `parts`: her pikselde hangi tuşun göründüğü (tıklamak için).
//!
//! `Frame::compose` katmanları istenen LED rengi, yoğunluğu ve vurgulanan tuşla birleştirir;
//! yeniden çizim yalnızca bakış açısı veya boyut değişince gerekir.

mod math;
mod model;

use math::*;
pub use model::Model;

/// Tıklanabilir parçalar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Part {
    None = 0,
    Body,
    Left,
    Right,
    Wheel,
    Forward,
    Back,
}

impl Part {
    pub const COUNT: usize = 7;
    pub fn from_index(i: usize) -> Part {
        use Part::*;
        [None, Body, Left, Right, Wheel, Forward, Back][i.min(Self::COUNT - 1)]
    }
}

/// Renk seçenekleri (Hawk'ın sitesindeki dosya adlarıyla).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variant {
    White,
    Black,
    Red,
    Pink,
}

impl Variant {
    pub const ALL: [Variant; 4] = [Variant::Black, Variant::White, Variant::Red, Variant::Pink];

    pub fn key(self) -> &'static str {
        match self {
            Variant::White => "White",
            Variant::Black => "Black",
            Variant::Red => "Red",
            Variant::Pink => "Pink",
        }
    }

    pub fn from_key(s: &str) -> Option<Variant> {
        Variant::ALL.into_iter().find(|v| v.key().eq_ignore_ascii_case(s))
    }

    /// Hawk'ın sunucusundaki resmî model.
    pub fn url(self) -> String {
        format!("https://design.hawkchair.com/static/sayfalar/hawkWebsite/glbsOrj/hm220{}.glb", self.key())
    }

    pub fn file_name(self) -> String {
        format!("hm220-{}.glb", self.key().to_ascii_lowercase())
    }
}

/// Kamera: hedefin etrafında küresel koordinatlar (derece).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// 0: fareye önden bakış, 180: arkadan (kullanıcının gördüğü gibi).
    pub yaw: f32,
    /// Yatayın üstünde yükseklik açısı.
    pub pitch: f32,
    /// Görüş alanı (dikey, derece).
    pub fov: f32,
    /// Kadrajı büyütme (1 = farenin tamamı rahatça sığar).
    pub zoom: f32,
}

impl View {
    /// Ana görünüm: önden-sağdan, yukarıdan 3/4 açı (tekerlek ve yan tuşlar görünür).
    pub const HERO: View = View { yaw: 38., pitch: 26., fov: 22., zoom: 1.12 };
    /// Tuş seçimi için: arkadan ve yukarıdan, tekerlek yukarıda.
    pub const TOP: View = View { yaw: 180., pitch: 62., fov: 22., zoom: 1.0 };
}

/// Işık ayarları.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Yere düşen gölgenin koyuluğu (0–1). Açık temada daha yumuşak.
    pub shadow: f32,
    /// Pozlama çarpanı.
    pub exposure: f32,
}

impl Default for Style {
    fn default() -> Self {
        Style { shadow: 0.62, exposure: 1.0 }
    }
}

pub struct Frame {
    pub width: usize,
    pub height: usize,
    /// Doğrusal RGB (önceden saydamlıkla çarpılmış) + saydamlık.
    base: Vec<[f32; 4]>,
    /// LED ışığının katkısı; LED'in kendisi 1'in üstündedir.
    led: Vec<f32>,
    /// Her pikselde en çok görünen parça ve o parçanın pikseldeki payı.
    parts: Vec<(Part, f32)>,
}

impl Frame {
    /// Pikseldeki parça (dışarısı için `Part::None`).
    pub fn part_at(&self, x: usize, y: usize) -> Part {
        if x >= self.width || y >= self.height {
            return Part::None;
        }
        self.parts[y * self.width + x].0
    }

    /// Katmanları birleştirir: `led` sRGB renk, `intensity` 0–1, `highlight` vurgulanan tuş ve
    /// sRGB rengi. Çıktı: sRGB, saydamlık önceden çarpılmamış, satır satır RGBA8.
    pub fn compose(&self, led: [u8; 3], intensity: f32, highlight: Option<(Part, [u8; 3])>) -> Vec<u8> {
        let lc = [srgb_to_linear(led[0]), srgb_to_linear(led[1]), srgb_to_linear(led[2])];
        let hl = highlight.map(|(p, c)| (p, [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])]));
        let mut out = vec![0u8; self.width * self.height * 4];
        for (i, (b, &f)) in self.base.iter().zip(&self.led).enumerate() {
            let k = f * intensity;
            let mut rgb = [b[0] + lc[0] * k, b[1] + lc[1] * k, b[2] + lc[2] * k];
            // LED'in kendisi doyar: rengi beyaza doğru açılır.
            let over = (k - 1.0).max(0.0);
            for c in rgb.iter_mut() {
                *c += over * over * 0.08;
            }
            let mut a = (b[3] + (k * 0.9).min(1.0) * (1.0 - b[3])).clamp(0.0, 1.0);
            if let Some((p, hc)) = hl {
                let (pp, cov) = self.parts[i];
                if pp == p && p != Part::None {
                    let t = 0.55 * cov;
                    for c in 0..3 {
                        rgb[c] = rgb[c] * (1.0 - t) + hc[c] * 0.9 * t * b[3];
                    }
                    a = a.max(b[3]);
                }
            }
            let o = &mut out[i * 4..i * 4 + 4];
            if a > 0.0 {
                for c in 0..3 {
                    o[c] = linear_to_srgb(tonemap(rgb[c] / a));
                }
            }
            o[3] = (a * 255.0).round() as u8;
        }
        out
    }
}

/// HDR değerleri yumuşakça sıkıştırır (filmik omuz).
fn tonemap(x: f32) -> f32 {
    let x = x.max(0.0);
    // Narkowicz ACES yaklaşımı, beyaz plastik patlamasın diye hafif kısılmış.
    let (a, b, c, d, e) = (2.51, 0.03, 2.43, 0.59, 0.14);
    ((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0.0, 1.0)
}

// ── Kamera ─────────────────────────────────────────────────────────────────

struct Camera {
    pos: V3,
    fwd: V3,
    right: V3,
    up: V3,
    half_h: f32,
    aspect: f32,
}

impl Camera {
    fn new(model: &Model, v: View, aspect: f32) -> Self {
        let size = model.max - model.min;
        let target = V3::new(0.0, size.y * 0.42, 0.0);
        let (yaw, pitch) = (v.yaw.to_radians(), v.pitch.to_radians());
        // Farenin önü +z yönünde; yaw 0 iken kamera önde durur.
        let dir = V3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
        let half_h = (v.fov.to_radians() * 0.5).tan();
        // Farenin kadraja sığacağı uzaklık: boy dar kenara, genişlik geniş kenara göre.
        let radius = size.z.max(size.x) * 0.5 + 6.0;
        let fit = radius / (half_h * aspect.min(1.0));
        let dist = fit / v.zoom;
        let pos = target + dir * dist;
        let fwd = (target - pos).norm();
        // glTF sağ elli: sağ = ileri × yukarı.
        let right = fwd.cross(V3::new(0.0, 1.0, 0.0)).norm();
        let up = right.cross(fwd);
        Camera { pos, fwd, right, up, half_h, aspect }
    }

    /// Dünya noktası → (ekran x 0–1, ekran y 0–1, derinlik).
    fn project(&self, p: V3) -> (f32, f32, f32) {
        let d = p - self.pos;
        let z = d.dot(self.fwd);
        let x = d.dot(self.right) / (z * self.half_h * self.aspect);
        let y = d.dot(self.up) / (z * self.half_h);
        ((x + 1.0) * 0.5, (1.0 - y) * 0.5, z)
    }

    fn ray(&self, u: f32, v: f32) -> V3 {
        let x = (u * 2.0 - 1.0) * self.half_h * self.aspect;
        let y = (1.0 - v * 2.0) * self.half_h;
        (self.fwd + self.right * x + self.up * y).norm()
    }
}

// ── Rasterleştirme ─────────────────────────────────────────────────────────

const NONE: u32 = u32::MAX;

/// Görünürlük tamponu: her örnekte üçgen ve perspektif-doğru ağırlıklar.
#[derive(Clone, Copy)]
struct Hit {
    depth: f32,
    tri: u32,
    b1: f32,
    b2: f32,
}

const EMPTY: Hit = Hit { depth: f32::MAX, tri: NONE, b1: 0.0, b2: 0.0 };

/// Üçgenleri `w`×`h` örneğe rasterleştirir. `project`: dünya → (x piksel, y piksel, derinlik).
/// `accept`: hangi üçgenlerin çizileceği. `opaque` verilirse onun derinliğinin önündekiler kalır.
fn rasterize(
    model: &Model,
    w: usize,
    h: usize,
    project: &(dyn Fn(V3) -> (f32, f32, f32) + Sync),
    accept: &(dyn Fn(&model::Tri) -> bool + Sync),
    opaque: Option<&[Hit]>,
) -> Vec<Hit> {
    let proj: Vec<(f32, f32, f32)> = model.vertices.iter().map(|v| project(v.pos)).collect();
    let mut buf = vec![EMPTY; w * h];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).max(1);
    let rows_per = h.div_ceil(threads * 3).max(1);
    let next = std::sync::Mutex::new(buf.chunks_mut(rows_per * w).enumerate());
    let (next, proj) = (&next, &proj);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(move || loop {
                let Some((ci, band)) = next.lock().unwrap().next() else { break };
                let y0 = ci * rows_per;
                let y1 = y0 + band.len() / w;
                for (ti, t) in model.tris.iter().enumerate() {
                    if !accept(t) {
                        continue;
                    }
                    let [a, b, c] = t.v.map(|i| proj[i as usize]);
                    if a.2 <= 0.1 || b.2 <= 0.1 || c.2 <= 0.1 {
                        continue;
                    }
                    let miny = a.1.min(b.1).min(c.1).floor().max(y0 as f32) as i64;
                    let maxy = a.1.max(b.1).max(c.1).ceil().min(y1 as f32 - 1.0) as i64;
                    if miny > maxy {
                        continue;
                    }
                    let minx = a.0.min(b.0).min(c.0).floor().max(0.0) as i64;
                    let maxx = a.0.max(b.0).max(c.0).ceil().min(w as f32 - 1.0) as i64;
                    if minx > maxx {
                        continue;
                    }
                    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
                    if area.abs() < 1e-9 {
                        continue;
                    }
                    let inv = 1.0 / area;
                    let (iza, izb, izc) = (1.0 / a.2, 1.0 / b.2, 1.0 / c.2);
                    for y in miny..=maxy {
                        let py = y as f32 + 0.5;
                        let row = (y as usize - y0) * w;
                        for x in minx..=maxx {
                            let px = x as f32 + 0.5;
                            let w0 = ((b.0 - px) * (c.1 - py) - (b.1 - py) * (c.0 - px)) * inv;
                            let w1 = ((c.0 - px) * (a.1 - py) - (c.1 - py) * (a.0 - px)) * inv;
                            let w2 = 1.0 - w0 - w1;
                            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                                continue;
                            }
                            // Perspektif-doğru: 1/z doğrusal değişir.
                            let iz = w0 * iza + w1 * izb + w2 * izc;
                            let z = 1.0 / iz;
                            let i = row + x as usize;
                            if z >= band[i].depth {
                                continue;
                            }
                            if let Some(op) = opaque {
                                if z > op[y as usize * w + x as usize].depth + 0.05 {
                                    continue;
                                }
                            }
                            band[i] = Hit { depth: z, tri: ti as u32, b1: w1 * izb * z, b2: w2 * izc * z };
                        }
                    }
                }
            });
        }
    });
    buf
}

/// Bir isabetteki yüzey bilgisi.
struct Surface {
    pos: V3,
    normal: V3,
    uv: [f32; 2],
    material: usize,
    part: Part,
}

fn surface(model: &Model, h: &Hit) -> Surface {
    let t = &model.tris[h.tri as usize];
    let [a, b, c] = t.v.map(|i| model.vertices[i as usize]);
    let b0 = 1.0 - h.b1 - h.b2;
    let pos = a.pos * b0 + b.pos * h.b1 + c.pos * h.b2;
    let mut normal = (a.normal * b0 + b.normal * h.b1 + c.normal * h.b2).norm();
    if normal.len() < 0.5 {
        normal = (b.pos - a.pos).cross(c.pos - a.pos).norm();
    }
    let uv = [
        a.uv[0] * b0 + b.uv[0] * h.b1 + c.uv[0] * h.b2,
        a.uv[1] * b0 + b.uv[1] * h.b1 + c.uv[1] * h.b2,
    ];
    Surface { pos, normal, uv, material: t.material as usize, part: t.part }
}

// ── Gölge haritası ─────────────────────────────────────────────────────────

/// Işık yönünden dik izdüşümlü derinlik haritası.
struct ShadowMap {
    size: usize,
    dir: V3,
    sx: V3,
    sy: V3,
    extent: f32,
    depth: Vec<f32>,
}

impl ShadowMap {
    fn new(model: &Model, dir: V3, size: usize, extent: f32) -> ShadowMap {
        let dir = dir.norm();
        let helper = if dir.y.abs() > 0.9 { V3::new(0.0, 0.0, 1.0) } else { V3::new(0.0, 1.0, 0.0) };
        let sx = helper.cross(dir).norm();
        let sy = dir.cross(sx);
        let mut m = ShadowMap { size, dir, sx, sy, extent, depth: Vec::new() };
        let s = size as f32;
        let proj = |p: V3| {
            let (u, v) = m.uv(p);
            // Derinlik: ışıktan uzaklık (küçük = ışığa yakın).
            (u * s, v * s, 1000.0 - p.dot(dir))
        };
        let hits = rasterize(model, size, size, &proj, &|t| !model.materials[t.material as usize].blend, None);
        m.depth = hits.iter().map(|h| h.depth).collect();
        m
    }

    fn uv(&self, p: V3) -> (f32, f32) {
        ((p.dot(self.sx) / self.extent + 1.0) * 0.5, (1.0 - p.dot(self.sy) / self.extent) * 0.5)
    }

    /// Işık alma oranı (0: tam gölge). `radius_mm`: yumuşaklık, `bias_mm`: kendi kendini gölgeleme payı.
    fn light(&self, p: V3, radius_mm: f32, bias_mm: f32) -> f32 {
        let (u, v) = self.uv(p);
        let d = 1000.0 - p.dot(self.dir) - bias_mm;
        let texel = self.extent * 2.0 / self.size as f32;
        let r = (radius_mm / texel).max(0.5);
        let n = 4i32;
        let mut lit = 0.0;
        let mut total = 0.0;
        for j in -n..=n {
            for i in -n..=n {
                let (fx, fy) = (i as f32 / n as f32, j as f32 / n as f32);
                if fx * fx + fy * fy > 1.0 {
                    continue;
                }
                let x = (u * self.size as f32 + fx * r) as i64;
                let y = (v * self.size as f32 + fy * r) as i64;
                total += 1.0;
                if x < 0 || y < 0 || x >= self.size as i64 || y >= self.size as i64 {
                    lit += 1.0;
                    continue;
                }
                if self.depth[y as usize * self.size + x as usize] >= d {
                    lit += 1.0;
                }
            }
        }
        lit / total
    }
}

// ── Işık ───────────────────────────────────────────────────────────────────

/// Stüdyo ortamı: üstte geniş bir softbox, solda ve sağ arkada şerit ışıklar.
/// `rough` büyüdükçe kenarlar yumuşar ve ışık ortalamaya yaklaşır.
fn studio(r: V3, rough: f32) -> f32 {
    let soft = 0.02 + rough * 0.45;
    let base = if r.y >= 0.0 { mix(0.08, 0.3, r.y) } else { mix(0.06, 0.01, (-r.y).min(1.0)) };
    let lobe = |dir: V3, size: f32, power: f32| {
        let c = r.dot(dir.norm());
        power * smoothstep(size - soft, size + soft * 0.4, c)
    };
    let top = lobe(V3::new(-0.15, 1.0, -0.25), 0.9, 1.5);
    let left = lobe(V3::new(-1.0, 0.45, -0.2), 0.94, 1.2);
    let rim = lobe(V3::new(0.9, 0.35, 0.8), 0.95, 1.3);
    let sharp = base + top + left + rim;
    // Çok pürüzlü yüzeylerde ortam ortalaması.
    let avg = 0.45 + 0.35 * r.y.max(0.0);
    mix(sharp, avg, smoothstep(0.55, 1.0, rough))
}

fn key_dir() -> V3 {
    V3::new(-0.45, 1.0, -0.3).norm()
}

/// Sahne sabitleri: model ve kameradan bağımsız ışık hesapları için.
struct Lights {
    key: ShadowMap,
    top: ShadowMap,
    led_pos: V3,
    /// Tekerlek yuvası (LED'in kendi ışıdığı hacim).
    slot_min: V3,
    slot_max: V3,
}

fn shade(model: &Model, s: &Surface, view: V3, lights: &Lights, decal: Option<[f32; 4]>) -> ([f32; 3], f32) {
    let mat = &model.materials[s.material];
    let mut albedo = [mat.color[0], mat.color[1], mat.color[2]];
    if let Some(t) = mat.texture {
        let c = model.textures[t].sample(s.uv);
        for i in 0..3 {
            albedo[i] *= c[i];
        }
    }
    let mut n = s.normal;
    if n.dot(view) < 0.0 {
        n = -n;
    }
    let mut metallic = mat.metallic;
    let mut rough = mat.roughness.clamp(0.04, 1.0);
    let mut spec_k = mat.specular.clamp(0.0, 1.0);
    if let Some(d) = decal {
        for i in 0..3 {
            albedo[i] = albedo[i] * (1.0 - d[3]) + d[i] * d[3];
        }
        metallic *= 1.0 - d[3];
        rough = mix(rough, 0.8, d[3]);
        spec_k = mix(spec_k, 0.5, d[3]);
    }
    // Beyaz plastik gibi çok parlak boyalı yüzeyler (roughness 0) ekranda ayna gibi durmasın.
    rough = rough.max(0.16);
    let nv = n.dot(view).max(0.0);

    // Ortam kapatma: tabana yakın ve dar yuvalarda biraz kararır.
    let ao = 0.55 + 0.45 * smoothstep(0.0, 9.0, s.pos.y);
    let sky = lights.top.light(s.pos, 1.5, 0.6);
    let occl = ao * (0.55 + 0.45 * sky);

    // Yaygın: yarım küre + anahtar ışık (gölgeli).
    let key = key_dir();
    let nl = n.dot(key).max(0.0);
    let shadow = if nl > 0.0 { lights.key.light(s.pos, 0.8, 0.5) } else { 0.0 };
    let hemi = mix(0.18, 0.62, n.y * 0.5 + 0.5) * occl;
    let diffuse = hemi + nl * 1.55 * shadow;

    // Yansıma: stüdyo ortamı + anahtar ışığın parlaması.
    let r = n * (2.0 * n.dot(view)) - view;
    let f0 = 0.04 * spec_k * 1.2;
    let fres = f0 + (1.0 - f0) * (1.0 - nv).powi(5) * (1.0 - rough).powi(2);
    let env = studio(r, rough) * occl.powf(0.5);
    let hv = (key + view).norm();
    let shin = 2.0 / (rough * rough).max(1e-3) - 2.0;
    let glint = n.dot(hv).max(0.0).powf(shin) * (shin + 8.0) / 25.0 * nl * shadow * 0.9;
    let mut rgb = [0f32; 3];
    for i in 0..3 {
        let f = mix(fres, albedo[i], metallic);
        let d = albedo[i] * (1.0 - metallic) * diffuse;
        rgb[i] = d + (env + glint) * f * (if metallic > 0.0 { 1.0 } else { spec_k.max(0.25) });
    }

    // LED: tekerleğin yarı saydam halkası ışır; yuvanın içi ve çevresi bu ışığı alır.
    let mut led = 0.0;
    let (lo, hi) = (lights.slot_min, lights.slot_max);
    let inside = s.pos.x > lo.x && s.pos.x < hi.x && s.pos.z > lo.z && s.pos.z < hi.z && s.pos.y > lo.y && s.pos.y < hi.y;
    if s.part == Part::Wheel && mat.name != "tekerlek" {
        led += 2.6;
    } else if s.part == Part::Wheel {
        // Lastik: halkaya yakın kenarlarda ışık sızar.
        led += 0.12;
    } else if inside {
        let depth = 1.0 - smoothstep(lo.y, hi.y, s.pos.y);
        led += 0.6 + 1.2 * depth;
    }
    let to = lights.led_pos - s.pos;
    let dist = to.len();
    let l = to * (1.0 / dist.max(1e-3));
    let fall = 1.0 / (1.0 + (dist / 7.0).powi(2));
    let reflect = (albedo[0] + albedo[1] + albedo[2]).clamp(0.3, 1.5);
    led += (n.dot(l) * 0.7 + 0.3).max(0.0) * fall * 0.8 * reflect;
    (rgb, led)
}

/// Fareyi `width`×`height` piksel olarak çizer. `ss`: piksel başına kenar örnek sayısı (1–4).
pub fn render(model: &Model, view: View, style: Style, width: usize, height: usize, ss: usize) -> Frame {
    let ss = ss.clamp(1, 4);
    let (sw, sh) = (width * ss, height * ss);
    let cam = Camera::new(model, view, width as f32 / height as f32);

    let extent = (model.max - model.min).len() * 0.75;
    let wc = model.wheel_center();
    let wsize = model.wheel_max - model.wheel_min;
    let lights = Lights {
        key: ShadowMap::new(model, key_dir(), 1024, extent),
        top: ShadowMap::new(model, V3::new(0.0, 1.0, 0.0), 512, extent),
        led_pos: V3::new(wc.x, model.wheel_max.y - wsize.y * 0.15, wc.z),
        slot_min: V3::new(wc.x - wsize.x * 0.5 - 0.6, model.wheel_min.y - 2.0, wc.z - wsize.z * 0.5 - 1.0),
        slot_max: V3::new(wc.x + wsize.x * 0.5 + 0.6, wc.y, wc.z + wsize.z * 0.5 + 1.0),
    };

    let proj = |p: V3| {
        let (x, y, z) = cam.project(p);
        (x * sw as f32, y * sh as f32, z)
    };
    let opaque = rasterize(model, sw, sh, &proj, &|t| !model.materials[t.material as usize].blend, None);
    let decals = rasterize(model, sw, sh, &proj, &|t| model.materials[t.material as usize].blend, Some(&opaque));

    // Örnek başına gölgelendirme (satır bantları paralel).
    let n = sw * sh;
    let mut col = vec![[0f32; 4]; n];
    let mut led = vec![0f32; n];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).max(1);
    let rows_per = sh.div_ceil(threads * 4).max(1);
    {
        let next = std::sync::Mutex::new(col.chunks_mut(rows_per * sw).zip(led.chunks_mut(rows_per * sw)).enumerate());
        let (next, opaque, decals, cam, lights) = (&next, &opaque, &decals, &cam, &lights);
        let ground_glow = V3::new(wc.x, 0.0, wc.z);
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(move || loop {
                    let Some((ci, (cb, lb))) = next.lock().unwrap().next() else { break };
                    let base = ci * rows_per * sw;
                    for j in 0..cb.len() {
                        let i = base + j;
                        let h = &opaque[i];
                        if h.tri != NONE {
                            let srf = surface(model, h);
                            let view = (cam.pos - srf.pos).norm();
                            let d = &decals[i];
                            let decal = (d.tri != NONE).then(|| {
                                let ds = surface(model, d);
                                let m = &model.materials[ds.material];
                                let mut c = m.color;
                                if let Some(t) = m.texture {
                                    let tc = model.textures[t].sample(ds.uv);
                                    for k in 0..4 {
                                        c[k] *= tc[k];
                                    }
                                }
                                c
                            });
                            let (rgb, l) = shade(model, &srf, view, lights, decal);
                            let e = style.exposure;
                            cb[j] = [rgb[0] * e, rgb[1] * e, rgb[2] * e, 1.0];
                            lb[j] = l;
                        } else {
                            // Zemin: görünmez, yalnızca gölge ve LED yansıması.
                            let (x, y) = (i % sw, i / sw);
                            let rd = cam.ray((x as f32 + 0.5) / sw as f32, (y as f32 + 0.5) / sh as f32);
                            if rd.y >= -1e-4 {
                                continue;
                            }
                            let t = -cam.pos.y / rd.y;
                            let p = cam.pos + rd * t;
                            let contact = 1.0 - lights.top.light(p, 7.0, 0.0);
                            let near = 1.0 - lights.top.light(p, 2.0, 0.0);
                            let key = 1.0 - lights.key.light(p, 3.5, 0.0);
                            let a = (contact * 0.55 + near * 0.3 + key * 0.35).min(1.0) * style.shadow;
                            cb[j] = [0.0, 0.0, 0.0, a];
                            let g = p - ground_glow;
                            let gd = (g.x * g.x * 0.6 + g.z * g.z * 0.25).sqrt();
                            lb[j] = 0.12 * (-(gd / 16.0).powi(2)).exp() * (1.0 - near * 0.9);
                        }
                    }
                });
            }
        });
    }

    // Parlama: LED'in kendisi (>1) etrafa yumuşakça taşar.
    let mut glow: Vec<f32> = led.iter().map(|&l| (l - 1.5).max(0.0)).collect();
    let r = (sw.max(sh) as f32 * 0.006).max(2.0) as usize;
    for _ in 0..3 {
        glow = box_blur(&glow, sw, sh, r);
    }
    for (l, g) in led.iter_mut().zip(&glow) {
        *l += g * 1.1;
    }

    // Örnekleri piksele indir.
    let mut base = vec![[0f32; 4]; width * height];
    let mut led_px = vec![0f32; width * height];
    let mut parts = vec![(Part::None, 0.0); width * height];
    let k = 1.0 / (ss * ss) as f32;
    for y in 0..height {
        for x in 0..width {
            let mut acc = [0f32; 4];
            let mut la = 0.0;
            let mut counts = [0u8; Part::COUNT];
            for sy in 0..ss {
                for sx in 0..ss {
                    let i = (y * ss + sy) * sw + x * ss + sx;
                    let c = col[i];
                    // Önceden çarpılmış saydamlık.
                    acc[0] += c[0] * c[3];
                    acc[1] += c[1] * c[3];
                    acc[2] += c[2] * c[3];
                    acc[3] += c[3];
                    la += led[i];
                    let h = &opaque[i];
                    let p = if h.tri == NONE { Part::None } else { model.tris[h.tri as usize].part };
                    counts[p as usize] += 1;
                }
            }
            let o = y * width + x;
            base[o] = acc.map(|c| c * k);
            led_px[o] = la * k;
            let best = (0..Part::COUNT).max_by_key(|&i| counts[i]).unwrap_or(0);
            parts[o] = (Part::from_index(best), counts[best] as f32 * k);
        }
    }
    Frame { width, height, base, led: led_px, parts }
}

fn box_blur(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut tmp = vec![0f32; w * h];
    let mut out = vec![0f32; w * h];
    let norm = 1.0 / (2 * r + 1) as f32;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let mut acc = 0.0;
        for x in 0..=r.min(w - 1) {
            acc += row[x];
        }
        for x in 0..w {
            tmp[y * w + x] = acc * norm;
            if x + r + 1 < w {
                acc += row[x + r + 1];
            }
            if x >= r {
                acc -= row[x - r];
            }
        }
    }
    for x in 0..w {
        let mut acc = 0.0;
        for y in 0..=r.min(h - 1) {
            acc += tmp[y * w + x];
        }
        for y in 0..h {
            out[y * w + x] = acc * norm;
            if y + r + 1 < h {
                acc += tmp[(y + r + 1) * w + x];
            }
            if y >= r {
                acc -= tmp[(y - r) * w + x];
            }
        }
    }
    out
}
