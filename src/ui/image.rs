//! Render prepared terminal image protocols without blocking the UI thread.

use std::cell::RefCell;

use ratatui::{
    layout::{Rect, Size},
    widgets::Paragraph,
    Frame,
};
use ratatui_image::Image;

use crate::{
    image_render::{Choice, Frame as Prepared, Key, Mode, Worker, DEFAULT_CELL},
    models::DecodedImage,
};

mod display;
use display::Display;

struct Renderer {
    /// `None` without a live terminal: images are then drawn as half-blocks.
    display: Option<Display>,
    preference: Choice,
    worker: Option<Worker>,
    failed: bool,
}

thread_local! {
    static RENDERER: RefCell<Renderer> = const { RefCell::new(Renderer {
        display: None, preference: Choice::Auto, worker: None, failed: false,
    }) };
}

/// Read what the live terminal supports from the environment, which needs no
/// query and so consumes no terminal input.
pub fn attach_live() {
    attach(Display::from_environment(
        |name| std::env::var(name).ok(),
        display::window_cell,
    ));
}

fn attach(display: Display) {
    RENDERER.with_borrow_mut(|renderer| renderer.display = Some(display));
}

/// Take the image protocol setting; an unknown value means automatic.
pub fn set_preference(value: &str) {
    let preference = Choice::parse(value).unwrap_or_default();
    RENDERER.with_borrow_mut(|renderer| renderer.preference = preference);
}

/// Poll completed work without blocking. A completed protocol needs a redraw.
pub fn pump() -> bool {
    RENDERER.with_borrow_mut(|renderer| renderer.worker.as_mut().is_some_and(Worker::pump))
}

/// Release cached frames when no image remains visible in either panel/viewer.
pub fn clear() {
    RENDERER.with_borrow_mut(|renderer| {
        if let Some(worker) = &mut renderer.worker {
            worker.clear();
        }
    });
}

/// Render an image. Until its worker finishes, the picture before it stays, or
/// a short message when there was none.
pub fn render(frame: &mut Frame<'_>, area: Rect, image: &DecodedImage, zoom: u8, pan: (u32, u32)) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    RENDERER.with_borrow_mut(|renderer| {
        renderer.start_worker();
        let mode = renderer.mode();
        let cell = renderer.cell(mode);
        let Some(worker) = renderer.worker.as_mut() else {
            unavailable(frame, area);
            return;
        };
        let key = Key {
            image: image.clone(),
            size: Size::new(area.width, area.height),
            zoom: zoom.max(1),
            pan,
            mode,
            cell,
        };
        draw_cached(frame, area, worker, key);
    });
}

fn draw_cached(frame: &mut Frame<'_>, area: Rect, worker: &mut Worker, key: Key) {
    if let Some((_, prepared)) = worker.cache.iter().find(|(cached, _)| *cached == key) {
        if let Some(prepared) = prepared {
            draw(frame, area, prepared);
        } else {
            unavailable(frame, area);
        }
    } else {
        worker.request(key);
        if !draw_last(frame, area, worker) {
            frame.render_widget(Paragraph::new("Preparing image…"), area);
        }
    }
}

/// Keep the picture before on screen while the next one is prepared, instead
/// of blinking. `false` when there is none made for this area.
fn draw_last(frame: &mut Frame<'_>, area: Rect, worker: &Worker) -> bool {
    let size = Size::new(area.width, area.height);
    let last = worker.cache.front().filter(|(key, _)| key.size == size);
    let Some((_, Some(last))) = last else {
        return false;
    };
    draw(frame, area, last);
    true
}

/// Draw the picture shown before while the next one is read.
pub fn render_last(frame: &mut Frame<'_>, area: Rect) -> bool {
    RENDERER.with_borrow(|renderer| {
        let worker = renderer.worker.as_ref();
        worker.is_some_and(|worker| draw_last(frame, area, worker))
    })
}

fn draw(frame: &mut Frame<'_>, area: Rect, prepared: &Prepared) {
    frame.render_widget(Image::new(&prepared.protocol), area);
    transmit(frame, area, &prepared.transmit);
}

fn transmit(frame: &mut Frame<'_>, area: Rect, sequence: &str) {
    if sequence.is_empty() {
        return;
    }
    let cell = &mut frame.buffer_mut()[(area.x, area.y)];
    let symbol = format!("{sequence}{}", cell.symbol());
    cell.set_symbol(&symbol);
}

fn unavailable(frame: &mut Frame<'_>, area: Rect) {
    frame.render_widget(
        Paragraph::new("Cannot show image · Esc, then Enter to open externally"),
        area,
    );
}

impl Renderer {
    fn mode(&self) -> Mode {
        self.display
            .as_ref()
            .map_or(Mode::Halfblocks, |display| display.mode(self.preference))
    }

    /// The terminal is asked for its cell size only where pixels depend on it.
    fn cell(&self, mode: Mode) -> (u16, u16) {
        self.display
            .filter(|_| matches!(mode, Mode::Kitty | Mode::Sixel))
            .and_then(|display| (display.cell)())
            .unwrap_or(DEFAULT_CELL)
    }

    fn start_worker(&mut self) {
        self.start_worker_with(Worker::start);
    }

    fn start_worker_with(&mut self, start: impl FnOnce() -> std::io::Result<Worker>) {
        if self.worker.is_none() && !self.failed {
            match start() {
                Ok(worker) => self.worker = Some(worker),
                Err(_) => self.failed = true,
            }
        }
    }
}

#[cfg(test)]
mod tests;
