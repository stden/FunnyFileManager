//! The gallery's cursor, what it loads and what it keeps.

use super::*;
use std::sync::Arc;

fn gallery(count: usize, current: usize, grid: Grid) -> Gallery {
    let paths: Vec<PathBuf> = (0..count).map(|n| format!("{n}.png").into()).collect();
    let current = paths[current].clone();
    let gallery = Gallery::new(paths, &current).expect("the picture is listed");
    gallery.set_grid(grid);
    gallery
}

fn picture() -> DecodedImage {
    DecodedImage {
        width: 1,
        height: 1,
        format: "PNG",
        size: 1,
        pixels: Arc::from([0; 4]),
    }
}

const GRID: Grid = Grid {
    columns: 3,
    rows: 2,
};

#[test]
fn a_grid_holds_whole_tiles_and_never_fewer_than_one() {
    assert_eq!(Grid::fitting(65, 20), GRID);
    let least = Grid::fitting(5, 2);
    assert_eq!((least.columns, least.rows), (1, 1));
}

#[test]
fn a_picture_outside_the_folder_has_no_gallery() {
    assert!(Gallery::new(vec!["a.png".into()], Path::new("b.png")).is_none());
}

#[test]
fn every_move_stops_at_the_ends() {
    use GalleryMove::{Down, First, Last, Left, PageDown, PageUp, Right, Up};
    for (from, to, expected) in [
        (0, Left, 0),
        (4, Left, 3),
        (6, Right, 7),
        (7, Right, 7),
        (1, Up, 1),
        (4, Up, 1),
        (1, Down, 4),
        (5, Down, 7),
        (6, Down, 6),
        (2, PageUp, 0),
        (7, PageUp, 1),
        (1, PageDown, 7),
        (5, First, 0),
        (5, Last, 7),
    ] {
        let mut gallery = gallery(8, from, GRID);
        gallery.go(to);
        assert_eq!(gallery.current().1, expected + 1, "{from} {to:?}");
    }
}

#[test]
fn only_the_pictures_on_screen_are_requested() {
    let mut gallery = gallery(8, 7, GRID);
    assert_eq!(gallery.visible(), 6..8);
    for name in ["6.png", "7.png"] {
        let (path, state) = gallery.next_request().expect("a pending tile");
        assert_eq!(path, Path::new(name));
        *state = ImageState::Loading(1);
    }
    assert!(gallery.next_request().is_none());
}

#[test]
fn thumbnails_far_from_the_cursor_are_released() {
    let mut gallery = gallery(30, 0, GRID);
    *gallery.thumbnail_mut(Path::new("0.png")).unwrap() = ImageState::Ready(picture());
    gallery.go(GalleryMove::PageDown);
    let first = |gallery: &mut Gallery| gallery.thumbnail_mut(Path::new("0.png")).cloned();
    assert_eq!(first(&mut gallery), Some(ImageState::Ready(picture())));
    gallery.go(GalleryMove::PageDown);
    assert_eq!(first(&mut gallery), Some(ImageState::Pending));
    assert!(gallery.thumbnail_mut(Path::new("other.png")).is_none());
}

#[test]
fn the_sheet_is_composed_again_only_after_a_change() {
    let mut gallery = gallery(2, 0, GRID);
    let composed = Cell::new(0);
    let draw = |gallery: &Gallery| {
        gallery.sheet(|_, _| {
            composed.set(composed.get() + 1);
            picture()
        })
    };
    let first = draw(&gallery);
    assert!(Arc::ptr_eq(&first.pixels, &draw(&gallery).pixels));
    assert_eq!(composed.get(), 1);
    gallery.go(GalleryMove::Right);
    draw(&gallery);
    *gallery.thumbnail_mut(Path::new("0.png")).unwrap() = ImageState::Failed(String::new());
    draw(&gallery);
    assert_eq!(composed.get(), 3);
}
