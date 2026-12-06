//! cargo run -p mouse3d --release --example preview -- <model.glb> <çıktı-dizini>
use mouse3d::{render, Model, Part, Style, View};

fn save(path: &str, w: usize, h: usize, rgba: &[u8]) {
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgba).unwrap();
}

fn main() {
    let mut args = std::env::args().skip(1);
    let glb = args.next().expect("model.glb");
    let dir = args.next().unwrap_or_else(|| ".".into());
    let t = std::time::Instant::now();
    let model = Model::from_glb(&std::fs::read(glb).unwrap()).unwrap();
    println!("load: {:?}, {} tris, size {:?}", t.elapsed(), model.tris.len(), model.max - model.min);
    let t = std::time::Instant::now();
    let hero = render(&model, View::HERO, Style::default(), 720, 560, 2);
    println!("hero: {:?}", t.elapsed());
    save(&format!("{dir}/hero-off.png"), 720, 560, &hero.compose([0x2e, 0xe6, 0xf5], 0.0, None));
    save(&format!("{dir}/hero-cyan.png"), 720, 560, &hero.compose([0x2e, 0xe6, 0xf5], 1.0, None));
    save(&format!("{dir}/hero-red.png"), 720, 560, &hero.compose([0xff, 0x30, 0x30], 1.0, None));
    let t = std::time::Instant::now();
    let top = render(&model, View::TOP, Style::default(), 520, 600, 2);
    println!("top: {:?}", t.elapsed());
    save(&format!("{dir}/top.png"), 520, 600, &top.compose([0xb0, 0x50, 0xff], 1.0, Some((Part::Left, [0x0a, 0x84, 0xff]))));
    save(&format!("{dir}/top-back.png"), 520, 600, &top.compose([0xb0, 0x50, 0xff], 0.6, Some((Part::Back, [0x0a, 0x84, 0xff]))));
}
