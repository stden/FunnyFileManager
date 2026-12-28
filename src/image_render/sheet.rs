//! Purpose: One picture made of thumbnails, so that a gallery goes through the
//! same terminal protocols as a single image.

use std::sync::Arc;

use image::{imageops, Rgba, RgbaImage};

use crate::models::{DecodedImage, Grid, ImageState, SheetKey};

/// Pixels of one tile and of the free edge around its picture.
const TILE: (u32, u32) = (160, 144);
const EDGE: u32 = 8;
/// The frame of the tile under the cursor.
const FRAME: u32 = 4;

const GROUND: Rgba<u8> = Rgba([20, 22, 34, 255]);
const WAITING: Rgba<u8> = Rgba([52, 56, 74, 255]);
const FAILED: Rgba<u8> = Rgba([110, 36, 36, 255]);
const CURSOR: Rgba<u8> = Rgba([255, 214, 64, 255]);

/// A copy of `image` that fits a tile; a smaller picture keeps its size.
pub fn thumbnail(image: &DecodedImage) -> DecodedImage {
    let (width, height) = (TILE.0 - 2 * EDGE, TILE.1 - 2 * EDGE);
    let source = RgbaImage::from_raw(image.width, image.height, image.pixels.to_vec());
    let fits = image.width <= width && image.height <= height;
    let Some(source) = source.filter(|_| !fits) else {
        return image.clone();
    };
    let small = image::DynamicImage::ImageRgba8(source)
        .thumbnail(width, height)
        .into_rgba8();
    decoded(small, image)
}

/// Draw `tiles` in the rows of the grid.
pub fn compose(key: &SheetKey, tiles: &[ImageState]) -> DecodedImage {
    let Grid { columns, rows } = key.grid;
    let side = |count: usize, tile: u32| u32::try_from(count).unwrap_or(1).saturating_mul(tile);
    let mut sheet = RgbaImage::from_pixel(side(columns, TILE.0), side(rows, TILE.1), GROUND);
    for (index, tile) in tiles.iter().enumerate() {
        let left = side(index % columns, TILE.0);
        let top = side(index / columns, TILE.1);
        if index == key.selected {
            fill(&mut sheet, (left, top), TILE, CURSOR);
            let inner = (TILE.0 - 2 * FRAME, TILE.1 - 2 * FRAME);
            fill(&mut sheet, (left + FRAME, top + FRAME), inner, GROUND);
        }
        draw(&mut sheet, (left, top), tile);
    }
    let shape = DecodedImage {
        width: 0,
        height: 0,
        format: "Gallery",
        size: 0,
        pixels: Arc::from([]),
    };
    decoded(sheet, &shape)
}

fn draw(sheet: &mut RgbaImage, (left, top): (u32, u32), tile: &ImageState) {
    let (width, height) = (TILE.0 - 2 * EDGE, TILE.1 - 2 * EDGE);
    let place = (left + EDGE, top + EDGE);
    let picture = match tile {
        ImageState::Ready(image) => {
            RgbaImage::from_raw(image.width, image.height, image.pixels.to_vec())
        }
        ImageState::Failed(_) => return fill(sheet, place, (width, height), FAILED),
        ImageState::Pending | ImageState::Loading(_) => None,
    };
    let Some(picture) = picture else {
        return fill(sheet, place, (width, height), WAITING);
    };
    let x = place.0 + width.saturating_sub(picture.width()) / 2;
    let y = place.1 + height.saturating_sub(picture.height()) / 2;
    imageops::overlay(sheet, &picture, i64::from(x), i64::from(y));
}

fn fill(sheet: &mut RgbaImage, at: (u32, u32), size: (u32, u32), color: Rgba<u8>) {
    let block = RgbaImage::from_pixel(size.0, size.1, color);
    imageops::replace(sheet, &block, i64::from(at.0), i64::from(at.1));
}

fn decoded(pixels: RgbaImage, like: &DecodedImage) -> DecodedImage {
    DecodedImage {
        width: pixels.width(),
        height: pixels.height(),
        pixels: Arc::from(pixels.into_raw()),
        ..like.clone()
    }
}

#[cfg(test)]
mod tests;
