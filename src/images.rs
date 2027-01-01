//! Bounded loading of PNG, JPEG, GIF, WebP and BMP images away from the event loop.

use std::{io::Cursor, path::Path, sync::Arc};

use image::{metadata::Orientation, DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

use crate::fileload::{read_regular, Loaded};
pub use crate::values::image::DecodedImage;

mod png_preview;

const MAX_COMPRESSED_BYTES: u64 = 32 * 1024 * 1024;
const MAX_PIXELS: u64 = 16 * 1024 * 1024;
const MAX_DIMENSION: u32 = 16_384;
const MAX_DECODE_BYTES: u64 = 128 * 1024 * 1024;

/// Only known extensions enter image loading; content is verified by decoder.
pub fn is_supported_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            ["png", "jpg", "jpeg", "gif", "webp", "bmp"]
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

/// Image extensions routed to the OS image editor on F4 (excludes text formats like SVG).
pub fn is_image_path(path: &Path) -> bool {
    const EXTENSIONS: &[&str] = &[
        "png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff", "ico", "dib", "avif", "heic",
        "heif", "jfif",
    ];
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            EXTENSIONS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

/// Read only a regular bounded file, check dimensions before allocating pixels,
/// and honour image orientation metadata.
pub fn decode(path: &Path) -> Result<DecodedImage, String> {
    let bytes = image_bytes(path)?;
    decode_bytes(bytes)
}

fn image_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = match read_regular(path, MAX_COMPRESSED_BYTES).map_err(|e| e.to_string())? {
        Loaded::Bytes(bytes) => bytes,
        Loaded::NotRegular => return Err("Not a regular file".to_owned()),
        Loaded::TooLarge(_) => return Err("Image file exceeds 32 MiB".to_owned()),
    };
    Ok(bytes)
}

fn open_reader<R: std::io::BufRead + std::io::Seek>(source: R) -> Result<ImageReader<R>, String> {
    ImageReader::new(source)
        .with_guessed_format()
        .map_err(|e| e.to_string())
}

fn decode_bytes(bytes: Vec<u8>) -> Result<DecodedImage, String> {
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let (mut image, orientation, format) = decode_pixels(&bytes)?;
    drop(bytes);
    image.apply_orientation(orientation);
    let image = image.into_rgba8();
    Ok(DecodedImage {
        width: image.width(),
        height: image.height(),
        format,
        size,
        pixels: Arc::from(image.into_raw()),
    })
}

fn decode_pixels(bytes: &[u8]) -> Result<(DynamicImage, Orientation, &'static str), String> {
    let mut reader = open_reader(Cursor::new(bytes))?;
    let format = match reader.format() {
        Some(ImageFormat::Png) => {
            if let Some((preview, orientation)) = png_preview::decode(bytes)? {
                return Ok((preview, orientation, "PNG"));
            }
            "PNG"
        }
        Some(ImageFormat::Jpeg) => "JPEG",
        Some(ImageFormat::Gif) => "GIF",
        Some(ImageFormat::WebP) => "WEBP",
        Some(ImageFormat::Bmp) => "BMP",
        _ => return Err("Not a supported image".to_owned()),
    };
    reader.limits(decode_limits());
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS || decoder.total_bytes() > MAX_DECODE_BYTES
    {
        return Err("Image dimensions exceed the viewing limit".to_owned());
    }
    let orientation = decoder.orientation().map_err(|e| e.to_string())?;
    let image = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    Ok((image, orientation, format))
}

fn decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    limits
}

#[cfg(test)]
mod tests;
