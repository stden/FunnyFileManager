//! Resize straight from the shared image or a borrowed view of the zoomed area.

use super::Key;
use image::{imageops, imageops::FilterType, ImageBuffer, Rgba, RgbaImage};

pub(super) fn resize(key: &Key, bounds: (u32, u32)) -> Option<RgbaImage> {
    let image = &key.image;
    if image.width == 0 || image.height == 0 {
        return None;
    }
    let source =
        ImageBuffer::<Rgba<u8>, _>::from_raw(image.width, image.height, image.pixels.as_ref())?;
    let zoom = u32::from(key.zoom.max(1));
    let width = (image.width / zoom).max(1);
    let height = (image.height / zoom).max(1);
    let (w, h) = dimensions(width, height, bounds)?;
    if zoom == 1 {
        return Some(imageops::resize(&source, w, h, FilterType::Triangle));
    }
    let x = key.pan.0.min(image.width - width);
    let y = key.pan.1.min(image.height - height);
    let crop = imageops::crop_imm(&source, x, y, width, height);
    Some(imageops::resize(&*crop, w, h, FilterType::Triangle))
}

/// Keep the aspect ratio, rounding the shorter dimension to the nearest pixel.
fn dimensions(width: u32, height: u32, (w, h): (u32, u32)) -> Option<(u32, u32)> {
    let scaled = |axis, target, divisor| {
        let divisor = u64::from(divisor);
        let value = u64::from(axis) * u64::from(target) + divisor / 2;
        u32::try_from(value.checked_div(divisor)?.max(1)).ok()
    };
    if u64::from(width) * u64::from(h) >= u64::from(height) * u64::from(w) {
        Some((w, scaled(height, w, width)?))
    } else {
        Some((scaled(width, h, height)?, h))
    }
}
