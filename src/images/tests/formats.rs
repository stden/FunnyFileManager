//! Purpose: GIF, WebP and BMP decoding, under the same limits as PNG and JPEG.

use super::*;

fn refused(name: &str, bytes: &[u8]) -> String {
    let dir = tempfile::tempdir().expect("temporary directory");
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).expect("fixture");
    decode(&path).expect_err(name)
}

/// A GIF of a `screen` canvas holding one `frame`, both as width and height.
fn gif(screen: u16, frame: u16) -> Vec<u8> {
    let (screen, frame) = (screen.to_le_bytes(), frame.to_le_bytes());
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend([screen, screen].concat());
    // A two-colour global table.
    bytes.extend([0x80, 0, 0, 0, 0, 0, 255, 255, 255]);
    bytes.extend([0x2c, 0, 0, 0, 0]);
    bytes.extend([frame, frame].concat());
    bytes.extend([0, 2, 2, 0x44, 0x01, 0, 0x3b]);
    bytes
}

#[test]
fn gif_webp_and_bmp_extensions_are_viewable() {
    for name in ["a.gif", "a.GIF", "a.webp", "a.WebP", "a.bmp", "a.BMP"] {
        assert!(is_supported_path(Path::new(name)), "{name}");
    }
}

#[test]
fn gif_webp_and_bmp_decode_with_metadata() {
    for (name, format, label) in [
        ("image.gif", ImageFormat::Gif, "GIF"),
        ("image.webp", ImageFormat::WebP, "WEBP"),
        ("image.bmp", ImageFormat::Bmp, "BMP"),
    ] {
        let (_dir, path) = image_file(name, format);
        let image = decode(&path).expect(name);
        assert_eq!((image.width(), image.height()), (2, 1), "{name}");
        assert_eq!(image.format(), label);
        assert_eq!(image.pixels.len(), 8);
    }
}

#[test]
fn an_animated_gif_shows_its_first_frame() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let path = dir.path().join("animated.gif");
    let frame = |red, blue| {
        image::Frame::new(image::RgbaImage::from_pixel(
            1,
            1,
            image::Rgba([red, 0, blue, 255]),
        ))
    };
    let mut bytes = Vec::new();
    image::codecs::gif::GifEncoder::new(&mut bytes)
        .encode_frames([frame(255, 0), frame(0, 255)])
        .expect("GIF fixture");
    std::fs::write(&path, bytes).expect("fixture");
    let image = decode(&path).expect("first frame");
    assert_eq!(*image.pixels, [255, 0, 0, 255]);
}

#[test]
fn oversized_gif_webp_and_bmp_are_refused_before_decoding() {
    // 5000 × 5000 in each header: the sides fit, the pixel count does not.
    let side: u32 = 5000;
    let mut bmp = b"BM".to_vec();
    for word in [54, 0, 54, 40, side, side] {
        bmp.extend(u32::to_le_bytes(word));
    }
    bmp.extend([1, 0, 24, 0]);
    bmp.extend([0; 24]);
    let mut webp = b"RIFF\x12\0\0\0WEBPVP8L\x05\0\0\0\x2f".to_vec();
    webp.extend(((side - 1) | ((side - 1) << 14)).to_le_bytes());
    webp.push(0);
    for (name, bytes) in [
        ("huge.gif", gif(5000, 5000)),
        ("huge.webp", webp),
        ("huge.bmp", bmp),
    ] {
        let error = refused(name, &bytes);
        assert!(error.contains("dimensions"), "{name}: {error}");
    }
}

#[test]
fn a_gif_frame_far_larger_than_its_canvas_is_refused() {
    refused("frame-bomb.gif", &gif(1, u16::MAX));
}

#[test]
fn decode_bytes_reports_corrupt_png_body() {
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&[255, 0, 0, 255], 1, 1, image::ExtendedColorType::Rgba8)
        .expect("PNG fixture");
    png.truncate(png.len() - 6);
    assert!(decode_bytes(png).is_err());
}
