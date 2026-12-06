//! README görselleri için saydam arka planlı fare çizimleri:
//! art <modeller-dizini> <çıktı-dizini>
use mouse3d::{render, Model, Style, Variant, View};

fn save(path: &str, w: usize, h: usize, rgba: &[u8]) {
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.write_header().unwrap().write_image_data(rgba).unwrap();
}

fn main() {
    let mut a = std::env::args().skip(1);
    let models = a.next().unwrap();
    let out = a.next().unwrap();
    let leds = [(Variant::Black, [0x8f, 0x5c, 0xff]), (Variant::White, [0xb7, 0x8c, 0xff]), (Variant::Red, [0xff, 0x9f, 0x0a]), (Variant::Pink, [0xff, 0x37, 0x8f])];
    for (v, led) in leds {
        let m = Model::from_glb(&std::fs::read(format!("{models}/{}", v.file_name())).unwrap()).unwrap();
        let name = v.key().to_ascii_lowercase();
        let f = render(&m, View { zoom: 1.1, ..View::HERO }, Style { shadow: 0.7, exposure: 1.05 }, 1200, 800, 3);
        save(&format!("{out}/hero-{name}.png"), 1200, 800, &f.compose(led, 1.0, None));
        let f = render(&m, View { yaw: 150., pitch: 30., fov: 22., zoom: 1.1 }, Style { shadow: 0.7, exposure: 1.05 }, 900, 700, 3);
        save(&format!("{out}/back-{name}.png"), 900, 700, &f.compose(led, 1.0, None));
        let f = render(&m, View::HERO, Style { shadow: 0.7, exposure: 1.05 }, 900, 600, 3);
        save(&format!("{out}/off-{name}.png"), 900, 600, &f.compose(led, 0.0, None));
        if v == Variant::Black {
            // Uygulama simgesi için üstten, ışığı parlak kare.
            let f = render(&m, View { yaw: 180., pitch: 58., fov: 20., zoom: 1.0 }, Style { shadow: 0.0, exposure: 1.1 }, 1024, 1024, 2);
            save(&format!("{out}/icon-top.png"), 1024, 1024, &f.compose([0x9b, 0x5c, 0xff], 1.6, None));
        }
        println!("{name}");
    }
}
