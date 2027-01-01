//! Thumbnails keep their shape, and a sheet shows every state of a tile.

use super::*;

fn plain(width: u32, height: u32, color: Rgba<u8>) -> DecodedImage {
    let like = DecodedImage {
        width: 0,
        height: 0,
        format: "PNG",
        size: 7,
        pixels: Arc::from([]),
    };
    decoded(RgbaImage::from_pixel(width, height, color), &like)
}

fn pixel(image: &DecodedImage, x: u32, y: u32) -> Rgba<u8> {
    let pixels = image.pixels.to_vec();
    *RgbaImage::from_raw(image.width, image.height, pixels)
        .unwrap()
        .get_pixel(x, y)
}

#[test]
fn a_thumbnail_fits_the_tile_and_a_small_picture_is_left_alone() {
    let green = Rgba([0, 200, 0, 255]);
    let small = thumbnail(&plain(1440, 320, green));
    assert_eq!((small.width, small.height), (144, 32));
    assert_eq!((small.format, small.size), ("PNG", 7));
    let icon = plain(16, 16, green);
    assert_eq!(thumbnail(&icon), icon);
}

#[test]
fn tiles_show_the_picture_the_cursor_a_failure_and_a_wait() {
    let green = Rgba([0, 200, 0, 255]);
    let key = SheetKey {
        grid: Grid {
            columns: 2,
            rows: 2,
        },
        first: 0,
        selected: 1,
        finished: 2,
    };
    let sheet = compose(
        &key,
        &[
            ImageState::Ready(plain(20, 20, green)),
            ImageState::Failed("bad".into()),
            ImageState::Pending,
        ],
    );
    assert_eq!((sheet.width, sheet.height), (320, 288));
    assert_eq!(pixel(&sheet, 80, 72), green);
    assert_eq!(pixel(&sheet, 0, 0), GROUND);
    assert_eq!(pixel(&sheet, 160, 0), CURSOR);
    assert_eq!(pixel(&sheet, 165, 5), GROUND);
    assert_eq!(pixel(&sheet, 240, 72), FAILED);
    assert_eq!(pixel(&sheet, 80, 216), WAITING);
    assert_eq!(pixel(&sheet, 240, 216), GROUND);
}
