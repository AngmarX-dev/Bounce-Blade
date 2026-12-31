use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    render_svg_assets();
    render_font_asset();

    let host = env::var("HOST").unwrap_or_default();
    let target = env::var("TARGET").unwrap_or_default();
    if !host.contains("windows") || !target.contains("windows") {
        return;
    }

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let icon_path = out.join("bounce-blade.ico");
    fs::write(&icon_path, make_icon()).expect("write Windows icon");

    let mut resource = winres::WindowsResource::new();
    resource.set_icon(icon_path.to_str().expect("icon path is valid UTF-8"));
    resource.set("ProductName", "Bounce Blade");
    resource.set("FileDescription", "Bounce Blade: Reforged");
    resource.set("CompanyName", "AngmarX");
    resource.set("LegalCopyright", "Copyright (c) AngmarX");
    resource.compile().expect("compile Windows application resources");
}

// A small original 32x32 icon: a neon bouncing orb inside an abstract arena.
// The ICO contains a 32-bit BGRA bitmap and its 1-bit transparency mask.
fn make_icon() -> Vec<u8> {
    const W: usize = 32;
    let mut pixels = Vec::with_capacity(W * W * 4);
    let mut mask = vec![0u8; ((W + 31) / 32) * 4 * W];

    for y in 0..W {
        for x in 0..W {
            let dx = x as i32 - 15;
            let dy = y as i32 - 15;
            let arena = dx.abs() <= 12 && dy.abs() <= 12;
            let orb = (dx - 2) * (dx - 2) + (dy + 1) * (dy + 1) <= 64;
            let edge = (dx.abs() == 12 && dy.abs() <= 12)
                || (dy.abs() == 12 && dx.abs() <= 12);
            let (r, g, b, a) = if orb {
                (35u8, 235u8, 255u8, 255u8)
            } else if edge {
                (255u8, 185u8, 65u8, 255u8)
            } else if arena {
                (18u8, 28u8, 58u8, 255u8)
            } else {
                (0u8, 0u8, 0u8, 0u8)
            };
            pixels.extend_from_slice(&[b, g, r, a]);
            if a == 0 {
                let row = y * 4;
                mask[row + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }

    let mut dib = Vec::with_capacity(40 + pixels.len() + mask.len());
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(W as i32).to_le_bytes());
    dib.extend_from_slice(&((W * 2) as i32).to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&((pixels.len() + mask.len()) as u32).to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&pixels);
    dib.extend_from_slice(&mask);

    let mut ico = Vec::with_capacity(22 + dib.len());
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&[W as u8, W as u8, 0, 0]);
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&(dib.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(&dib);
    ico
}


fn render_svg_assets() {
    use resvg::{tiny_skia, usvg};

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    for name in ["blade", "drone", "shield", "crate", "portal", "core", "arena_overlay"] {
        let input = format!("assets/svg/{name}.svg");
        println!("cargo:rerun-if-changed={input}");
        let source = fs::read_to_string(&input).expect("read SVG source asset");
        let tree = usvg::Tree::from_str(&source, &usvg::Options::default())
            .unwrap_or_else(|error| panic!("invalid SVG {input}: {error}"));
        let size = tree.size().to_int_size();
        let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height())
            .expect("allocate SVG raster target");
        resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
        let png = pixmap.encode_png().expect("encode SVG raster as PNG");
        fs::write(out.join(format!("{name}.png")), png).expect("write rendered SVG texture");
    }
}


fn render_font_asset() {
    let input = "assets/fonts/Oxanium-VF.ttf.base64";
    println!("cargo:rerun-if-changed={input}");
    let encoded = fs::read_to_string(input).expect("read bundled Oxanium font");
    let bytes = decode_base64(&encoded).expect("decode bundled Oxanium font");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    fs::write(out.join("Oxanium-VF.ttf"), bytes).expect("write bundled Oxanium font");
}

fn decode_base64(input: &str) -> Result<Vec<u8>, &'static str> {
    let mut output = Vec::with_capacity(input.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0u8;
    for byte in input.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return Err("invalid base64 character in Oxanium font"),
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((buffer >> bits) as u8);
            buffer &= (1u32 << bits).wrapping_sub(1);
        }
    }
    if output.is_empty() {
        return Err("decoded Oxanium font is empty");
    }
    Ok(output)
}
