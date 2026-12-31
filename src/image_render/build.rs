//! Resize, composite transparency, and encode away from the UI thread.

use std::{
    fmt::Write as _,
    sync::atomic::{AtomicU32, Ordering},
};

use image::{imageops::FilterType, DynamicImage, Rgba, RgbaImage};
use ratatui::{
    buffer::Buffer,
    layout::{Rect, Size},
    widgets::Widget,
};
use ratatui_image::{
    protocol::{halfblocks::Halfblocks, iterm2::Iterm2, kitty::Kitty, sixel::Sixel, Protocol},
    Image,
};

use super::{Frame, Key, Mode, DEFAULT_CELL};

const MAX_RENDER_SIDE: u32 = 2048;
/// A sixel row holds six rows of pixels.
const SIXEL_BAND: u32 = 6;
/// The first character of a kitty image cell after its transmission.
const PLACEHOLDER: char = '\u{10EEEE}';

pub(super) fn frame(key: &Key) -> Option<Frame> {
    let protocol = protocol(key)?;
    let transmit = match &protocol {
        Protocol::Kitty(_) => transmission(&protocol),
        _ => String::new(),
    };
    Some(Frame { protocol, transmit })
}

pub(super) fn protocol(key: &Key) -> Option<Protocol> {
    let (image, size) = fitted(key)?;
    let graphics = match key.mode {
        Mode::Halfblocks => None,
        Mode::Iterm2 => iterm2(image, size),
        Mode::Kitty => kitty(image, size),
        Mode::Sixel => sixel(image, size),
    };
    or_halfblocks(graphics, key)
}

pub(super) fn or_halfblocks(graphics: Option<Protocol>, key: &Key) -> Option<Protocol> {
    graphics.or_else(|| {
        let (image, size) = fitted(key)?;
        Halfblocks::new(image, size).ok().map(Protocol::Halfblocks)
    })
}

/// Two ids per process: the worker caches two frames, so the terminal holds
/// at most two images, and two programs do not replace each other's.
pub(super) const fn image_id(process: u32, sequence: u32) -> u32 {
    ((process & 0xffff) << 8) | (1 + sequence % 2)
}

fn kitty(image: DynamicImage, size: Size) -> Option<Protocol> {
    static SEQUENCE: AtomicU32 = AtomicU32::new(0);
    let id = image_id(std::process::id(), SEQUENCE.fetch_add(1, Ordering::Relaxed));
    Kitty::new(image, size, id, false, true, false)
        .ok()
        .map(Protocol::Kitty)
}

/// Draw a kitty image once off screen and keep what precedes its first
/// placeholder. The buffer diff then repeats the transmission whenever the
/// screen loses that cell, under a popup or on a cleared terminal.
fn transmission(protocol: &Protocol) -> String {
    let area = Rect::from((ratatui::layout::Position::ORIGIN, protocol.size()));
    let mut buffer = Buffer::empty(area);
    Image::new(protocol).render(area, &mut buffer);
    buffer[(0, 0)]
        .symbol()
        .split_once(PLACEHOLDER)
        .map_or_default(|(transmit, _)| transmit.to_owned())
}

/// Clear `size` and draw `sequence` in it, leaving the cursor one cell on.
fn anchored(size: Size, sequence: &str) -> Option<String> {
    // The upstream prefix moves down `height` times. At the bottom edge the
    // last move is clamped, so moving up by `height` shifts the image up one
    // row. Clear each row but move only between rows, then return to the top.
    let clear = format!("\x1b[{}X", size.width);
    let mut data = clear.clone();
    for _ in 1..size.height {
        data.push_str("\x1b[1B");
        data.push_str(&clear);
    }
    if size.height > 1 {
        write!(&mut data, "\x1b[{}A", size.height - 1).ok()?;
    }
    // xterm's iTerm protocol currently ignores doNotMoveCursor. Save/restore
    // the terminal cursor and style, then advance by the one cell Ratatui's
    // forced-width diff associates with this sequence.
    write!(&mut data, "\x1b7{sequence}\x1b8\x1b[1C").ok()?;
    Some(data)
}

fn sixel(image: DynamicImage, size: Size) -> Option<Protocol> {
    let mut protocol = Sixel::new(image, size, false).ok()?;
    let (_, payload) = protocol.data.split_once("\x1bP")?;
    protocol.data = anchored(size, &format!("\x1bP{payload}"))?;
    Some(Protocol::Sixel(protocol))
}

fn iterm2(image: DynamicImage, size: Size) -> Option<Protocol> {
    let pixels = format!("width={}px;height={}px;", image.width(), image.height());
    // xterm.js otherwise derives height from width and fractional font metrics
    // can round into an extra row, scrolling when the image touches the bottom.
    let cells = format!(
        "width={};height={};preserveAspectRatio=0;",
        size.width, size.height
    );
    let mut protocol = Iterm2::new(image, size, false).ok()?;
    let (_, payload) = protocol.data.split_once("\x1b]1337;File=")?;
    protocol.data = anchored(size, &format!("\x1b]1337;File={payload}"))?.replace(&pixels, &cells);
    Some(Protocol::ITerm2(protocol))
}

fn fitted(key: &Key) -> Option<(DynamicImage, Size)> {
    let image = &key.image;
    let rgba = RgbaImage::from_raw(image.width, image.height, image.pixels.to_vec())?;
    let mut source = DynamicImage::ImageRgba8(rgba);
    if key.zoom > 1 {
        let width = (image.width / u32::from(key.zoom)).max(1);
        let height = (image.height / u32::from(key.zoom)).max(1);
        let x = key.pan.0.min(image.width.saturating_sub(width));
        let y = key.pan.1.min(image.height.saturating_sub(height));
        source = source.crop_imm(x, y, width, height);
    }
    let (width, height) = bounds(key);
    let source = source
        .resize(width, height, FilterType::Triangle)
        .into_rgba8();
    let image = checkerboard(&source);
    let (cell_width, cell_height) = cell(key);
    let size = Size::new(
        u16::try_from(image.width().div_ceil(cell_width)).ok()?,
        u16::try_from(image.height().div_ceil(cell_height)).ok()?,
    );
    Some((DynamicImage::ImageRgba8(image), size))
}

/// Kitty and sixel pixels are sized from the terminal's cell. The other modes
/// are scaled to cells by the terminal or by Ratatui.
fn cell(key: &Key) -> (u32, u32) {
    let (width, height) = match key.mode {
        Mode::Kitty | Mode::Sixel => key.cell,
        Mode::Halfblocks | Mode::Iterm2 => DEFAULT_CELL,
    };
    (u32::from(width), u32::from(height))
}

/// The pixels an image may take in the area of `key`.
pub(super) fn bounds(key: &Key) -> (u32, u32) {
    let (cell_width, cell_height) = cell(key);
    let width = (u32::from(key.size.width) * cell_width).clamp(1, MAX_RENDER_SIDE);
    let height = (u32::from(key.size.height) * cell_height).clamp(1, MAX_RENDER_SIDE);
    // A last, partial sixel row would reach below the area.
    let height = match key.mode {
        Mode::Sixel => (height - height % SIXEL_BAND).max(1),
        _ => height,
    };
    (width, height)
}

fn checkerboard(source: &RgbaImage) -> RgbaImage {
    let mut background = RgbaImage::from_fn(source.width(), source.height(), |x, y| {
        let shade = if (x / 8 + y / 8) % 2 == 0 { 192 } else { 128 };
        Rgba([shade, shade, shade, 255])
    });
    image::imageops::overlay(&mut background, source, 0, 0);
    background
}
