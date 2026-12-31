//! Multi-format and animated image fixture steps.

use cucumber::{given, then};
use image::ImageFormat;
use ratatui::style::Color;

use super::{image::select_image, BehaviorWorld};

fn image_format(kind: &str) -> ImageFormat {
    match kind.to_ascii_uppercase().as_str() {
        "PNG" => ImageFormat::Png,
        "JPEG" | "JPG" => ImageFormat::Jpeg,
        "GIF" => ImageFormat::Gif,
        "WEBP" => ImageFormat::WebP,
        "BMP" => ImageFormat::Bmp,
        other => panic!("unsupported test image format: {other}"),
    }
}

#[given(expr = "a {word} format image named {string} with size {int} by {int}")]
fn format_image(world: &mut BehaviorWorld, format: String, name: String, width: u32, height: u32) {
    let path = world.case().root.path().join("left").join(&name);
    let img = image::RgbaImage::from_pixel(width, height, image::Rgba([10, 20, 30, 255]));
    image::DynamicImage::ImageRgba8(img)
        .save_with_format(&path, image_format(&format))
        .unwrap();
    select_image(world, &name);
}

#[given(expr = "an animated GIF named {string} with size {int} by {int}")]
fn animated_gif(world: &mut BehaviorWorld, name: String, width: u32, height: u32) {
    let path = world.case().root.path().join("left").join(&name);
    let first = image::Frame::new(image::RgbaImage::from_pixel(
        width,
        height,
        image::Rgba([10, 20, 30, 255]),
    ));
    let second = image::Frame::new(image::RgbaImage::from_pixel(
        width,
        height,
        image::Rgba([200, 100, 50, 255]),
    ));
    let mut bytes = Vec::new();
    image::codecs::gif::GifEncoder::new(&mut bytes)
        .encode_frames([first, second])
        .unwrap();
    std::fs::write(&path, bytes).unwrap();
    select_image(world, &name);
}

#[then(expr = "the rendered screen does not contain RGB color {int}, {int}, {int}")]
fn lacks_rgb_color(world: &mut BehaviorWorld, r: u8, g: u8, b: u8) {
    let color = Color::Rgb(r, g, b);
    assert!(
        !world.case().screen.contains_color(color),
        "unexpected RGB color {color:?} rendered on screen"
    );
}
