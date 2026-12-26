use resvg::{tiny_skia, usvg};
use std::{fs, path::PathBuf};

fn render(asset: &str, width: u32) -> tiny_skia::Pixmap {
    println!("cargo:rerun-if-changed={asset}");
    let tree = usvg::Tree::from_data(&fs::read(asset).unwrap(), &usvg::Options::default()).unwrap();
    let scale = width as f32 / tree.size().width();
    let mut image =
        tiny_skia::Pixmap::new(width, (tree.size().height() * scale).round() as u32).unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut image.as_mut(),
    );
    image
}

fn poster(dir: &std::path::Path) {
    // The poster is about 510 points wide in the default window. A 1.25x
    // texture stays sharp on scaled displays without a full 2x allocation.
    let mut img = render("assets/flight.svg", 638);
    // A small fixed noise pattern gives the two inks a printed finish.
    let mut seed = 937_u32;
    for pixel in img.data_mut().as_chunks_mut::<4>().0 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let value = ((seed >> 28) as i8 - 7) * 2;
        for ch in &mut pixel[..3] {
            *ch = ch.saturating_add_signed(value);
        }
    }
    let mut png = png::Encoder::new(
        fs::File::create(dir.join("flight.png")).unwrap(),
        img.width(),
        img.height(),
    );
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .unwrap()
        .write_image_data(img.data())
        .unwrap();
}

fn main() {
    let dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    poster(&dir);
    let path = dir.join("ember.ico");
    let mut pixels = render("assets/mark.svg", 64).take();
    fs::write(dir.join("mark.rgba"), &pixels).unwrap();
    for px in pixels.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    let mut ico = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for n in [
        40u32 + 64 * 64 * 4 + 512,
        22,
        40,
        64,
        128,
        0x200001,
        0,
        64 * 64 * 4,
        0,
        0,
        0,
        0,
    ] {
        ico.extend(n.to_le_bytes());
    }
    for row in pixels.as_chunks::<256>().0.iter().rev() {
        ico.extend(row);
    }
    ico.extend([0; 512]);
    std::fs::write(&path, ico).unwrap();
    winresource::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .set("FileDescription", "Ember • Native Discord companion")
        .set("ProductName", "Ember")
        .compile()
        .unwrap();
}
