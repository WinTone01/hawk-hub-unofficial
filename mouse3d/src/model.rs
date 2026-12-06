//! Hawk'ın resmî HM220 GLB modelini okur (Draco sıkıştırmalı) ve çizime hazır üçgenlere çevirir.
//!
//! Model fare boyunca +Z önde (tekerlek tarafı), Y yukarı, birim milimetre olacak şekilde
//! döndürülür ve ölçeklenir; taban y = 0'a, gövde merkezi orijine oturur.

use std::collections::HashMap;

use draco_gltf::{ComponentType, MeshIndex, PackedAttribute, PrimitiveIndex, ValidationProfile};
use serde_json::Value;

use crate::math::V3;
use crate::Part;

/// Farenin boyu (kitapçık: 122 mm).
const LENGTH_MM: f32 = 122.0;

#[derive(Clone, Copy)]
pub struct Vertex {
    pub pos: V3,
    pub normal: V3,
    pub uv: [f32; 2],
}

#[derive(Clone)]
pub struct Texture {
    pub width: usize,
    pub height: usize,
    /// Doğrusal RGB + saydamlık.
    pub texels: Vec<[f32; 4]>,
}

impl Texture {
    /// Çift doğrusal örnekleme, tekrar eden sarma.
    pub fn sample(&self, uv: [f32; 2]) -> [f32; 4] {
        let (w, h) = (self.width as f32, self.height as f32);
        let x = uv[0] * w - 0.5;
        let y = uv[1] * h - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |xi: f32, yi: f32| {
            let xi = (xi as i64).rem_euclid(self.width as i64) as usize;
            let yi = (yi as i64).rem_euclid(self.height as i64) as usize;
            self.texels[yi * self.width + xi]
        };
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
        let mut o = [0f32; 4];
        for i in 0..4 {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bot = c[i] + (d[i] - c[i]) * fx;
            o[i] = top + (bot - top) * fy;
        }
        o
    }
}

#[derive(Clone)]
pub struct Material {
    pub name: String,
    /// Doğrusal RGB + saydamlık.
    pub color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    /// Speküler yansıma çarpanı (KHR_materials_specular).
    pub specular: f32,
    pub texture: Option<usize>,
    /// Saydam çıkartma (logo, etiket): opak yüzeyin üstüne bindirilir.
    pub blend: bool,
}

#[derive(Clone, Copy)]
pub struct Tri {
    pub v: [u32; 3],
    pub material: u16,
    pub part: Part,
}

pub struct Model {
    pub vertices: Vec<Vertex>,
    pub tris: Vec<Tri>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
    /// Sınırlar (mm, yerleştirildikten sonra).
    pub min: V3,
    pub max: V3,
    /// Tekerlek kutusu: LED ışığı buradan çıkar.
    pub wheel_min: V3,
    pub wheel_max: V3,
}

impl Model {
    pub fn wheel_center(&self) -> V3 {
        (self.wheel_min + self.wheel_max) * 0.5
    }
}

pub type Error = String;

fn err(e: impl std::fmt::Display) -> Error {
    e.to_string()
}

/// GLB kabını JSON ve BIN parçalarına ayırır.
fn split_glb(bytes: &[u8]) -> Result<(Value, &[u8]), Error> {
    if bytes.len() < 20 || &bytes[0..4] != b"glTF" {
        return Err("GLB dosyası değil".into());
    }
    let u32_at = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]) as usize;
    let json_len = u32_at(12);
    let json: Value = serde_json::from_slice(&bytes[20..20 + json_len]).map_err(err)?;
    let mut bin: &[u8] = &[];
    let o = 20 + json_len;
    if o + 8 <= bytes.len() {
        let len = u32_at(o);
        bin = &bytes[o + 8..(o + 8 + len).min(bytes.len())];
    }
    Ok((json, bin))
}

fn floats(a: &PackedAttribute) -> Vec<f32> {
    let b = a.bytes();
    let n = a.normalized();
    match a.component_type() {
        ComponentType::F32 => b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(),
        ComponentType::U16 => b
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]) as f32 / if n { 65535.0 } else { 1.0 })
            .collect(),
        ComponentType::I16 => b
            .chunks_exact(2)
            .map(|c| (i16::from_le_bytes([c[0], c[1]]) as f32 / if n { 32767.0 } else { 1.0 }).max(-1.0))
            .collect(),
        ComponentType::U8 => b.iter().map(|&c| c as f32 / if n { 255.0 } else { 1.0 }).collect(),
        ComponentType::I8 => b.iter().map(|&c| (c as i8 as f32 / if n { 127.0 } else { 1.0 }).max(-1.0)).collect(),
        _ => Vec::new(),
    }
}

fn f(v: &Value, key: &str, default: f32) -> f32 {
    v.get(key).and_then(Value::as_f64).map_or(default, |x| x as f32)
}

fn srgb_decode(c: u8) -> f32 {
    crate::math::srgb_to_linear(c)
}

fn load_image(bytes: &[u8]) -> Result<Texture, Error> {
    let img = image::load_from_memory(bytes).map_err(err)?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let texels = img
        .pixels()
        .map(|p| [srgb_decode(p[0]), srgb_decode(p[1]), srgb_decode(p[2]), p[3] as f32 / 255.0])
        .collect();
    Ok(Texture { width: w, height: h, texels })
}

/// Düğüm adından tıklanabilir parça (ana tuşlar ve yan tuşlar sonra ayrılır).
fn part_of(name: &str) -> Part {
    if name.contains("WHEEL") {
        Part::Wheel
    } else if name.contains("SIDEKEY") {
        Part::Forward
    } else if name.starts_with("6_KEY0") {
        Part::Left
    } else {
        Part::Body
    }
}

impl Model {
    /// GLB baytlarından modeli kurar.
    pub fn from_glb(bytes: &[u8]) -> Result<Model, Error> {
        let (json, bin) = split_glb(bytes)?;
        let imp = draco_gltf::parse(bytes, ValidationProfile::Gltf20).map_err(err)?;

        // Dokular: yalnızca renk dokuları (normal dokuları ince plastik dokusu, kullanılmıyor).
        let images = json["images"].as_array().cloned().unwrap_or_default();
        let views = json["bufferViews"].as_array().cloned().unwrap_or_default();
        let textures_json = json["textures"].as_array().cloned().unwrap_or_default();
        let mut textures = Vec::new();
        let mut tex_map: HashMap<usize, usize> = HashMap::new();
        let mut texture_for = |ti: usize| -> Option<usize> {
            let src = textures_json.get(ti)?.get("source")?.as_u64()? as usize;
            if let Some(&t) = tex_map.get(&src) {
                return Some(t);
            }
            let view = &views[images.get(src)?.get("bufferView")?.as_u64()? as usize];
            let off = view.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) as usize;
            let len = view.get("byteLength")?.as_u64()? as usize;
            let tex = load_image(bin.get(off..off + len)?).ok()?;
            textures.push(tex);
            tex_map.insert(src, textures.len() - 1);
            Some(textures.len() - 1)
        };

        let mut materials = Vec::new();
        for m in json["materials"].as_array().cloned().unwrap_or_default() {
            let pbr = &m["pbrMetallicRoughness"];
            let mut color = [1f32; 4];
            if let Some(c) = pbr["baseColorFactor"].as_array() {
                for (i, x) in c.iter().take(4).enumerate() {
                    color[i] = x.as_f64().unwrap_or(1.0) as f32;
                }
            }
            let ext = &m["extensions"]["KHR_materials_specular"];
            let specular = if ext.is_object() { f(ext, "specularFactor", 1.0) } else { 1.0 };
            let texture = pbr["baseColorTexture"]["index"].as_u64().and_then(|i| texture_for(i as usize));
            materials.push(Material {
                name: m["name"].as_str().unwrap_or("").to_string(),
                color,
                metallic: f(pbr, "metallicFactor", 1.0),
                roughness: f(pbr, "roughnessFactor", 1.0),
                specular,
                texture,
                blend: m["alphaMode"].as_str() == Some("BLEND"),
            });
        }
        if materials.is_empty() {
            materials.push(Material {
                name: "default".into(),
                color: [0.5, 0.5, 0.5, 1.0],
                metallic: 0.0,
                roughness: 0.5,
                specular: 1.0,
                texture: None,
                blend: false,
            });
        }

        let mut vertices = Vec::new();
        let mut tris = Vec::new();
        let nodes = json["nodes"].as_array().cloned().unwrap_or_default();
        let roots: Vec<usize> = json["scenes"][json["scene"].as_u64().unwrap_or(0) as usize]["nodes"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_u64().map(|x| x as usize)).collect())
            .unwrap_or_else(|| (0..nodes.len()).collect());
        let mut stack: Vec<(usize, Mat4)> = roots.into_iter().map(|n| (n, Mat4::IDENTITY)).collect();
        while let Some((ni, parent)) = stack.pop() {
            let Some(node) = nodes.get(ni) else { continue };
            let world = parent.mul(&Mat4::from_node(node));
            if let Some(children) = node["children"].as_array() {
                for c in children.iter().filter_map(Value::as_u64) {
                    stack.push((c as usize, world));
                }
            }
            let Some(mi) = node["mesh"].as_u64() else { continue };
            let part = part_of(node["name"].as_str().unwrap_or(""));
            let prims = json["meshes"][mi as usize]["primitives"].as_array().cloned().unwrap_or_default();
            for (pi, prim) in prims.iter().enumerate() {
                if prim["mode"].as_u64().unwrap_or(4) != 4 {
                    continue;
                }
                let geo = imp.read_primitive(PrimitiveIndex::new(MeshIndex(mi as usize), pi)).map_err(err)?;
                let attr = |s: &str| geo.attributes().iter().find(|a| a.semantic() == s);
                let Some(pos) = attr("POSITION").map(floats) else { continue };
                let nrm = attr("NORMAL").map(floats);
                let uv = attr("TEXCOORD_0").map(floats);
                let base = vertices.len() as u32;
                let count = pos.len() / 3;
                for i in 0..count {
                    let p = world.point(V3::new(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]));
                    let n = nrm
                        .as_ref()
                        .filter(|n| n.len() >= count * 3)
                        .map_or(V3::new(0.0, 1.0, 0.0), |n| world.vector(V3::new(n[i * 3], n[i * 3 + 1], n[i * 3 + 2])).norm());
                    let t = uv.as_ref().filter(|u| u.len() >= count * 2).map_or([0.0, 0.0], |u| [u[i * 2], u[i * 2 + 1]]);
                    vertices.push(Vertex { pos: p, normal: n, uv: t });
                }
                let material = prim["material"].as_u64().map_or(0, |m| m as usize).min(materials.len() - 1) as u16;
                let idx: Vec<u32> = match geo.indices() {
                    Some(ix) => {
                        let b = ix.bytes();
                        match ix.component_type() {
                            ComponentType::U8 => b.iter().map(|&x| x as u32).collect(),
                            ComponentType::U16 => b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as u32).collect(),
                            _ => b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(),
                        }
                    }
                    None => (0..count as u32).collect(),
                };
                for t in idx.chunks_exact(3) {
                    if t.iter().all(|&i| (i as usize) < count) {
                        tris.push(Tri { v: [base + t[0], base + t[1], base + t[2]], material, part });
                    }
                }
            }
        }
        if tris.is_empty() {
            return Err("modelde üçgen yok".into());
        }
        let mut model = Model {
            vertices,
            tris,
            materials,
            textures,
            min: V3::default(),
            max: V3::default(),
            wheel_min: V3::default(),
            wheel_max: V3::default(),
        };
        model.place();
        model.assign_buttons();
        Ok(model)
    }

    fn bounds(&self, filter: impl Fn(&Tri) -> bool) -> Option<(V3, V3)> {
        let mut lo = V3::new(f32::MAX, f32::MAX, f32::MAX);
        let mut hi = V3::new(f32::MIN, f32::MIN, f32::MIN);
        let mut any = false;
        for t in self.tris.iter().filter(|t| filter(t)) {
            for &i in &t.v {
                let p = self.vertices[i as usize].pos;
                lo = V3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                hi = V3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
                any = true;
            }
        }
        any.then_some((lo, hi))
    }

    /// Yön ve ölçek: model dosyada eğik duruyor. Gövde merkezinden tekerleğe giden yatay doğrultu
    /// +Z'ye çevrilir, boy 122 mm'ye ölçeklenir, taban y = 0'a ve merkez orijine alınır.
    fn place(&mut self) {
        let (lo, hi) = self.bounds(|_| true).unwrap();
        let center = (lo + hi) * 0.5;
        let angle = match self.bounds(|t| t.part == Part::Wheel) {
            Some((wl, wh)) => {
                let w = (wl + wh) * 0.5;
                (w.x - center.x).atan2(w.z - center.z)
            }
            None => 0.0,
        };
        // Y ekseni etrafında -angle döndür: tekerlek +Z yönüne gelir.
        let (s, c) = (-angle).sin_cos();
        let rot = |v: V3| V3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
        for v in &mut self.vertices {
            v.pos = rot(v.pos - center);
            v.normal = rot(v.normal);
        }
        let (lo, hi) = self.bounds(|_| true).unwrap();
        let scale = LENGTH_MM / (hi.z - lo.z).max(1e-6);
        let offset = V3::new(-(lo.x + hi.x) * 0.5, -lo.y, -(lo.z + hi.z) * 0.5);
        for v in &mut self.vertices {
            v.pos = (v.pos + offset) * scale;
        }
        let (lo, hi) = self.bounds(|_| true).unwrap();
        self.min = lo;
        self.max = hi;
        if let Some((wl, wh)) = self.bounds(|t| t.part == Part::Wheel) {
            self.wheel_min = wl;
            self.wheel_max = wh;
        }
    }

    /// Ana tuşları sol/sağ, yan tuşları ileri/geri olarak ayırır. Yan tuşlar sol taraftadır;
    /// bu yüzden yan tuşlarla aynı taraftaki ana tuş sol tuştur.
    fn assign_buttons(&mut self) {
        let centroid = |m: &Model, t: &Tri| {
            let [a, b, c] = t.v.map(|i| m.vertices[i as usize].pos);
            (a + b + c) * (1.0 / 3.0)
        };
        let side = self.bounds(|t| t.part == Part::Forward);
        let side_x = side.map_or(1.0, |(lo, hi)| (lo.x + hi.x) * 0.5);
        let side_z = side.map_or(0.0, |(lo, hi)| (lo.z + hi.z) * 0.5);
        for i in 0..self.tris.len() {
            let t = self.tris[i];
            let c = centroid(self, &t);
            self.tris[i].part = match t.part {
                Part::Left if c.x.signum() != side_x.signum() => Part::Right,
                Part::Forward if c.z < side_z => Part::Back,
                p => p,
            };
        }
    }
}

/// glTF düğüm dönüşümü (sütun sıralı 4×4).
#[derive(Clone, Copy)]
struct Mat4([f32; 16]);

impl Mat4 {
    const IDENTITY: Mat4 = Mat4([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);

    fn from_node(n: &Value) -> Mat4 {
        if let Some(m) = n["matrix"].as_array() {
            let mut o = [0f32; 16];
            for (i, x) in m.iter().take(16).enumerate() {
                o[i] = x.as_f64().unwrap_or(0.0) as f32;
            }
            return Mat4(o);
        }
        let arr = |k: &str, d: &[f32]| -> Vec<f32> {
            n[k].as_array().map_or(d.to_vec(), |a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect())
        };
        let t = arr("translation", &[0., 0., 0.]);
        let r = arr("rotation", &[0., 0., 0., 1.]);
        let s = arr("scale", &[1., 1., 1.]);
        let (x, y, z, w) = (r[0], r[1], r[2], r[3]);
        let rm = [
            1. - 2. * (y * y + z * z),
            2. * (x * y + z * w),
            2. * (x * z - y * w),
            2. * (x * y - z * w),
            1. - 2. * (x * x + z * z),
            2. * (y * z + x * w),
            2. * (x * z + y * w),
            2. * (y * z - x * w),
            1. - 2. * (x * x + y * y),
        ];
        Mat4([
            rm[0] * s[0],
            rm[1] * s[0],
            rm[2] * s[0],
            0.,
            rm[3] * s[1],
            rm[4] * s[1],
            rm[5] * s[1],
            0.,
            rm[6] * s[2],
            rm[7] * s[2],
            rm[8] * s[2],
            0.,
            t[0],
            t[1],
            t[2],
            1.,
        ])
    }

    fn mul(&self, o: &Mat4) -> Mat4 {
        let mut r = [0f32; 16];
        for c in 0..4 {
            for row in 0..4 {
                r[c * 4 + row] = (0..4).map(|k| self.0[k * 4 + row] * o.0[c * 4 + k]).sum();
            }
        }
        Mat4(r)
    }

    fn point(&self, p: V3) -> V3 {
        let m = &self.0;
        V3::new(
            m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12],
            m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13],
            m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14],
        )
    }

    fn vector(&self, p: V3) -> V3 {
        let m = &self.0;
        V3::new(
            m[0] * p.x + m[4] * p.y + m[8] * p.z,
            m[1] * p.x + m[5] * p.y + m[9] * p.z,
            m[2] * p.x + m[6] * p.y + m[10] * p.z,
        )
    }
}
