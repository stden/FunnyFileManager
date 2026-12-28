//! Purpose: The image viewer's gallery: the pictures of the folder, the cursor
//! over them and the thumbnails loaded so far.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::path::{Path, PathBuf};

use super::{DecodedImage, ImageState};

/// Tiles across and down one screen of the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub columns: usize,
    pub rows: usize,
}

impl Grid {
    /// The terminal cells one tile takes.
    const TILE: (u16, u16) = (20, 9);

    /// As many whole tiles as fit `width` by `height` cells, at least one.
    #[must_use]
    pub fn fitting(width: u16, height: u16) -> Self {
        Self {
            columns: usize::from(width / Self::TILE.0).max(1),
            rows: usize::from(height / Self::TILE.1).max(1),
        }
    }

    #[must_use]
    pub const fn page(self) -> usize {
        self.columns * self.rows
    }
}

/// How a key moves the gallery's cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GalleryMove {
    Left,
    Right,
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
}

/// What a composed screen of thumbnails was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetKey {
    pub grid: Grid,
    pub first: usize,
    pub selected: usize,
    /// Tiles of the screen that are no longer loading.
    pub finished: usize,
}

#[derive(Clone, Debug)]
pub struct Gallery {
    paths: Vec<PathBuf>,
    thumbnails: Vec<ImageState>,
    selected: usize,
    /// The grid last drawn; the keys move by what is on screen.
    grid: Cell<Grid>,
    sheet: RefCell<Option<(SheetKey, DecodedImage)>>,
}

impl Gallery {
    /// The gallery of `paths` with the cursor on `current`, which must be one of them.
    #[must_use]
    pub fn new(paths: Vec<PathBuf>, current: &Path) -> Option<Self> {
        let selected = paths.iter().position(|path| path == current)?;
        Some(Self {
            thumbnails: vec![ImageState::Pending; paths.len()],
            paths,
            selected,
            grid: Cell::new(Grid::fitting(80, 24)),
            sheet: RefCell::new(None),
        })
    }

    /// The path under the cursor, its number from one, and the number of pictures.
    #[must_use]
    pub fn current(&self) -> (&Path, usize, usize) {
        let nothing = Path::new("");
        let path = self.paths.get(self.selected);
        let path = path.map_or(nothing, PathBuf::as_path);
        (path, self.selected + 1, self.paths.len())
    }

    pub fn set_grid(&self, grid: Grid) {
        self.grid.set(grid);
    }

    /// The pictures on the screen that holds the cursor.
    #[must_use]
    pub fn visible(&self) -> Range<usize> {
        let page = self.grid.get().page();
        let first = self.selected / page * page;
        first..(first + page).min(self.paths.len())
    }

    /// Move the cursor, stopping at the first and last picture.
    pub fn go(&mut self, to: GalleryMove) {
        let grid = self.grid.get();
        let last = self.paths.len().saturating_sub(1);
        let back = |step: usize| self.selected.saturating_sub(step);
        let ahead = |step: usize| (self.selected + step).min(last);
        self.selected = match to {
            GalleryMove::Left => back(1),
            GalleryMove::Right => ahead(1),
            // A row without a tile above keeps the cursor in its column.
            GalleryMove::Up if self.selected < grid.columns => self.selected,
            GalleryMove::Up => back(grid.columns),
            GalleryMove::Down if self.selected / grid.columns == last / grid.columns => {
                self.selected
            }
            GalleryMove::Down => ahead(grid.columns),
            GalleryMove::PageUp => back(grid.page()),
            GalleryMove::PageDown => ahead(grid.page()),
            GalleryMove::First => 0,
            GalleryMove::Last => last,
        };
        self.forget_distant();
    }

    /// Keep thumbnails of this screen and its neighbours only, so that a folder
    /// of thousands of pictures does not fill the memory.
    fn forget_distant(&mut self) {
        let visible = self.visible();
        let page = self.grid.get().page();
        let near = visible.start.saturating_sub(page)..visible.end + page;
        for (index, thumbnail) in self.thumbnails.iter_mut().enumerate() {
            if !near.contains(&index) && matches!(thumbnail, ImageState::Ready(_)) {
                *thumbnail = ImageState::Pending;
            }
        }
    }

    /// The thumbnails on screen, in order.
    #[must_use]
    pub fn tiles(&self) -> &[ImageState] {
        self.thumbnails.get(self.visible()).unwrap_or_default()
    }

    /// The next thumbnail on screen that nobody has started to load.
    pub fn next_request(&mut self) -> Option<(PathBuf, &mut ImageState)> {
        let index = self
            .visible()
            .find(|&index| self.thumbnails.get(index) == Some(&ImageState::Pending))?;
        Some((
            self.paths.get(index)?.clone(),
            self.thumbnails.get_mut(index)?,
        ))
    }

    pub fn thumbnail_mut(&mut self, path: &Path) -> Option<&mut ImageState> {
        let index = self.paths.iter().position(|known| known == path)?;
        self.thumbnails.get_mut(index)
    }

    /// The composed screen, made by `compose` only when something on it changed.
    #[must_use]
    pub fn sheet(
        &self,
        compose: impl FnOnce(&SheetKey, &[ImageState]) -> DecodedImage,
    ) -> DecodedImage {
        let tiles = self.tiles();
        let loading =
            |tile: &&ImageState| matches!(tile, ImageState::Pending | ImageState::Loading(_));
        let first = self.visible().start;
        let key = SheetKey {
            grid: self.grid.get(),
            first,
            selected: self.selected - first,
            finished: tiles.len() - tiles.iter().filter(loading).count(),
        };
        let mut cached = self.sheet.borrow_mut();
        if let Some((_, image)) = cached.as_ref().filter(|(known, _)| *known == key) {
            return image.clone();
        }
        let image = compose(&key, tiles);
        *cached = Some((key, image.clone()));
        image
    }
}

#[cfg(test)]
mod tests;
