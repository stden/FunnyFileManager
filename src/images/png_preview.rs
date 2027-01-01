//! Decode large, non-interlaced PNG files one scanline at a time.

use super::{DynamicImage, Orientation, MAX_DIMENSION, MAX_PIXELS};
use std::io::Cursor;

mod filter;

const LIMIT: &str = "Image dimensions exceed the viewing limit";
// Limit decompression work independently of how small the output will be.
const SOURCE_PIXELS: u64 = 128 * 1024 * 1024;
const SOURCE_SIDE: u32 = 65_536;
// At most 48 MiB for pixels. Rotation and Arc conversion each need a second
// buffer, after the compressed bytes and decoder have already been dropped.
const PREVIEW_PIXELS: u64 = 12 * 1024 * 1024;
const DECODER_BYTES: usize = 8 * 1024 * 1024;

struct Plan {
    width: u32,
    height: u32,
    scale: u32,
}

fn plan(width: u32, height: u32) -> Result<Option<Plan>, String> {
    let pixels = u64::from(width) * u64::from(height);
    let side = width.max(height);
    if side <= MAX_DIMENSION && pixels <= MAX_PIXELS {
        return Ok(None);
    }
    if side <= SOURCE_SIDE && pixels <= SOURCE_PIXELS {
        for scale in 2..=4 {
            let width = width.div_ceil(scale);
            let height = height.div_ceil(scale);
            if width.max(height) <= MAX_DIMENSION
                && u64::from(width) * u64::from(height) <= PREVIEW_PIXELS
            {
                return Ok(Some(Plan {
                    width,
                    height,
                    scale,
                }));
            }
        }
    }
    Err(LIMIT.to_owned())
}

/// Small PNG files keep the ordinary decoder, including its interlacing support.
pub(super) fn decode(bytes: &[u8]) -> Result<Option<(DynamicImage, Orientation)>, String> {
    let limits = png::Limits {
        bytes: DECODER_BYTES,
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    let header = decoder.read_header_info().map_err(|e| e.to_string())?;
    let Some(plan) = plan(header.width, header.height)? else {
        return Ok(None);
    };
    if header.interlaced {
        return Err("Large interlaced PNG files cannot be previewed".to_owned());
    }
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    if reader.info().animation_control.is_some() {
        return Err("Large animated PNG files cannot be previewed".to_owned());
    }
    let preview = rows(&mut reader, &plan)?;
    let orientation = reader
        .info()
        .exif_metadata
        .as_deref()
        .and_then(Orientation::from_exif_chunk)
        .unwrap_or(Orientation::NoTransforms);
    Ok(Some((DynamicImage::ImageRgba8(preview), orientation)))
}

fn rows(reader: &mut png::Reader<Cursor<&[u8]>>, plan: &Plan) -> Result<image::RgbaImage, String> {
    let channels = reader.output_color_type().0.samples();
    let width = usize::try_from(plan.width).map_err(|_error| LIMIT)?;
    let scale = usize::try_from(plan.scale).map_err(|_error| LIMIT)?;
    let capacity = usize::try_from(plan.width * plan.height * 4).map_err(|_error| LIMIT)?;
    let mut output = Vec::with_capacity(capacity);
    let mut blocks = vec![filter::Block::default(); width];
    let height = reader.info().height;
    for line in 1..=height {
        let row = reader
            .next_row()
            .map_err(|e| e.to_string())?
            .ok_or("Missing PNG scanline")?;
        for (block, group) in blocks.iter_mut().zip(row.data().chunks(scale * channels)) {
            block.add(group, channels);
        }
        if line.is_multiple_of(plan.scale) || line == height {
            for block in &mut blocks {
                output.extend(std::mem::take(block).rgba());
            }
        }
    }
    reader.finish().map_err(|e| e.to_string())?;
    image::RgbaImage::from_raw(plan.width, plan.height, output).ok_or_else(|| LIMIT.to_owned())
}

#[cfg(test)]
mod tests;
