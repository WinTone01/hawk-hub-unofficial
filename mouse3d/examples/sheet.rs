//! Bakış açısı denemeleri: sheet <model.glb> <çıktı.png> yaw,pitch ...
use mouse3d::{render, Model, Style, View};
fn main() {
    let mut a = std::env::args().skip(1);
    let model = Model::from_glb(&std::fs::read(a.next().unwrap()).unwrap()).unwrap();
    let out = a.next().unwrap();
    let views: Vec<(f32, f32)> = a.map(|s| { let v: Vec<f32> = s.split(',').map(|x| x.parse().unwrap()).collect(); (v[0], v[1]) }).collect();
    let (w, h) = (420usize, 340usize);
    let mut img = vec![255u8; w * views.len() * h * 4];
    for (k, &(yaw, pitch)) in views.iter().enumerate() {
        let f = render(&model, View { yaw, pitch, fov: 22., zoom: 1.0 }, Style::default(), w, h, 2);
        let px = f.compose([0x2e, 0xe6, 0xf5], 1.0, None);
        for y in 0..h { for x in 0..w {
            let s = &px[(y * w + x) * 4..][..4];
            let a = s[3] as f32 / 255.0;
            let o = (y * w * views.len() + k * w + x) * 4;
            for c in 0..3 { img[o + c] = (s[c] as f32 * a + 246.0 * (1.0 - a)) as u8; }
        }}
    }
    let file = std::fs::File::create(out).unwrap();
    let mut enc = png::Encoder::new(file, (w * views.len()) as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.write_header().unwrap().write_image_data(&img).unwrap();
}
