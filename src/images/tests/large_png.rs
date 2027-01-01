//! Bounded previews for long PNG screenshots and scanline decoding errors.

use super::*;

fn tall_png() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut pixels = [0, 0, 255, 0, 255, 0, 0, 255, 0, 120, 0, 255].repeat(16_384);
    pixels.extend([50, 20, 10, 255].repeat(3));
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&pixels, 3, 16_385, image::ExtendedColorType::Rgba8)
        .expect("encode a tall image");
    bytes
}

#[test]
fn tall_png_is_filtered_with_alpha_and_keeps_partial_edge_blocks() {
    let bytes = tall_png();
    let size = u64::try_from(bytes.len()).unwrap();
    let image = decode_bytes(bytes).expect("downsampled preview");
    assert_eq!((image.width(), image.height()), (2, 8193));
    assert_eq!(image.format(), "PNG");
    assert_eq!(image.size(), size);
    assert_eq!(image.pixels.len(), 2 * 8193 * 4);
    assert!(image.pixels.starts_with(&[255, 0, 0, 128, 0, 120, 0, 255]));
    assert!(image.pixels.ends_with(&[50, 20, 10, 255].repeat(2)));
}

#[test]
fn tall_png_requires_complete_pixel_data_and_end_chunk() {
    let mut bytes = tall_png();
    bytes.truncate(bytes.len() - 6);
    assert!(decode_bytes(bytes.clone()).is_err());
    bytes.truncate(bytes.len() / 2);
    assert!(decode_bytes(bytes.clone()).is_err());
    // A valid IHDR alone is enough to select previewing, but not to publish pixels.
    bytes.truncate(33);
    assert!(decode_bytes(bytes).is_err());
}

#[test]
fn corrupt_preview_image_data_is_rejected_even_with_an_intact_end_chunk() {
    let mut bytes = tall_png();
    let idat = bytes.windows(4).position(|w| w == b"IDAT").unwrap();
    bytes[idat + 4] ^= 0xff;
    assert!(decode_bytes(bytes).is_err());
}

#[test]
fn palette_transparency_is_applied_before_averaging_three_pixel_groups() {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 32_769, 1);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(vec![255, 0, 0, 0, 30, 0, 0, 0, 60]);
    encoder.set_trns(vec![0, 255, 255]);
    let mut indices = [0, 1, 2].repeat(10_922);
    indices.extend([0, 0, 0]);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&indices)
        .unwrap();
    let image = decode_bytes(bytes).unwrap();
    assert_eq!((image.width(), image.height()), (10_923, 1));
    assert!(image.pixels.starts_with(&[0, 15, 30, 170]));
    assert!(image.pixels.ends_with(&[0, 0, 0, 0]));
}

#[test]
fn preview_applies_exif_rotation_after_scaling_at_the_axis_limit() {
    let mut bytes = Vec::new();
    let mut encoder = image::codecs::png::PngEncoder::new(&mut bytes);
    // Big-endian TIFF orientation 6 asks for a clockwise quarter-turn.
    let exif = vec![
        b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 1, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0,
    ];
    encoder.set_exif_metadata(exif).unwrap();
    let mut row = vec![0; 65_536];
    row[..4].copy_from_slice(&[0, 10, 20, 30]);
    *row.last_mut().unwrap() = 200;
    encoder
        .write_image(&row, 65_536, 1, image::ExtendedColorType::L8)
        .unwrap();
    let image = decode_bytes(bytes).unwrap();
    assert_eq!((image.width(), image.height()), (1, 16_384));
    assert!(image.pixels.starts_with(&[15, 15, 15, 255]));
    assert!(image.pixels.ends_with(&[50, 50, 50, 255]));
}

#[test]
fn wide_png_normalizes_grayscale_rgb_and_sixteen_bit_samples() {
    use image::ExtendedColorType::{La8, Rgb8, L16, L8};
    for (kind, pixel, expected) in [
        (L8, vec![32], [32, 32, 32, 255]),
        (La8, vec![45, 70], [45, 45, 45, 70]),
        (La8, vec![90, 0], [0, 0, 0, 0]),
        (L16, vec![5, 5], [5, 5, 5, 255]),
        (Rgb8, vec![1, 2, 3], [1, 2, 3, 255]),
    ] {
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(&pixel.repeat(16_385), 16_385, 1, kind)
            .unwrap();
        let image = decode_bytes(bytes).unwrap();
        assert_eq!((image.width(), image.height()), (8193, 1));
        let (pixels, remainder) = image.pixels.as_chunks::<4>();
        assert_eq!(remainder, [0_u8; 0]);
        assert!(pixels.iter().all(|pixel| *pixel == expected));
    }
}

#[test]
fn large_interlaced_and_animated_pngs_stay_within_the_original_limit() {
    let mut interlaced = Vec::new();
    let mut info = png::Info::with_size(1, 16_385);
    info.interlaced = true;
    png::Encoder::with_info(&mut interlaced, info)
        .unwrap()
        .write_header()
        .unwrap();
    assert!(decode_bytes(interlaced).unwrap_err().contains("interlaced"));

    let mut animated = Vec::new();
    let mut encoder = png::Encoder::new(&mut animated, 16_385, 1);
    encoder.set_animated(1, 0).unwrap();
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&vec![0; 16_385])
        .unwrap();
    assert!(decode_bytes(animated).unwrap_err().contains("animated"));
}

/// Read a supplied real-world oversized screenshot without modifying it.
#[test]
#[ignore = "set FFM_TEST_LARGE_PNG to an oversized, non-interlaced PNG"]
fn external_png_preview() {
    let path = std::env::var_os("FFM_TEST_LARGE_PNG").expect("screenshot path");
    let image = decode(Path::new(&path)).expect("preview decodes");
    assert_eq!(image.format(), "PNG");
    assert_eq!(image.size(), std::fs::metadata(path).unwrap().len());
    let pixels = u64::from(image.width()) * u64::from(image.height());
    assert!(pixels > 0 && pixels <= MAX_PIXELS);
    assert_eq!(u64::try_from(image.pixels.len()).unwrap(), 4 * pixels);
    eprintln!(
        "Preview {} x {}, {} bytes",
        image.width(),
        image.height(),
        image.pixels.len()
    );
}
