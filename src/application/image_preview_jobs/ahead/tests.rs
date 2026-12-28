//! Neighbours are decoded before they are asked for, and memory stays bounded.

use super::*;
use crate::models::Panel;
use crate::ops::viewer::image;
use std::cell::Cell;
use std::time::Duration;

thread_local! {
    static DECODED: Cell<usize> = const { Cell::new(0) };
}

fn picture(bytes: usize) -> DecodedImage {
    DecodedImage {
        width: 1,
        height: 1,
        format: "PNG",
        size: 1,
        pixels: Arc::from(vec![0; bytes]),
    }
}

fn small(_: &Path) -> Result<DecodedImage, String> {
    DECODED.set(DECODED.get() + 1);
    Ok(picture(4))
}

fn large(_: &Path) -> Result<DecodedImage, String> {
    Ok(picture(REMEMBERED / 2))
}

fn names(memory: &Memory) -> Vec<PathBuf> {
    let memory = memory.lock().unwrap();
    memory.iter().map(|(path, _, _)| path.clone()).collect()
}

#[test]
fn a_picture_is_decoded_once_until_its_file_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.png");
    std::fs::write(&path, b"one").unwrap();
    let memory = Memory::default();
    for _ in 0..2 {
        assert!(remembered(&memory, &path, small).is_ok());
    }
    assert_eq!(DECODED.get(), 1);
    std::fs::write(&path, b"another").unwrap();
    assert!(remembered(&memory, &path, small).is_ok());
    assert_eq!((DECODED.get(), names(&memory).len()), (2, 1));
    let failed = remembered(&memory, Path::new("gone.png"), |_| Err("bad".into()));
    assert_eq!(failed, Err("bad".to_owned()));
}

#[test]
fn the_oldest_pictures_are_forgotten_past_the_limit() {
    let memory = Memory::default();
    for name in ["a", "b", "c"] {
        assert!(remembered(&memory, Path::new(name), large).is_ok());
    }
    assert_eq!(names(&memory), [PathBuf::from("c"), PathBuf::from("b")]);
}

/// Four pictures with the viewer on the second, not read yet.
fn viewing() -> (tempfile::TempDir, App) {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.png", "b.png", "c.png", "d.png"] {
        ::image::RgbaImage::new(1, 1)
            .save(dir.path().join(name))
            .unwrap();
    }
    let panel = Panel::new(dir.path().to_path_buf()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    Ahead::default().pump(&app);
    image::show(&mut app, &dir.path().join("b.png"));
    (dir, app)
}

fn finish_reading(app: &mut App) {
    let Overlay::Viewer(viewer) = &mut app.overlay else {
        panic!("the viewer is open");
    };
    viewer.image = Some(ImageState::Ready(picture(4)));
}

#[test]
fn both_neighbours_of_the_picture_on_screen_are_read_ahead() {
    let (dir, mut app) = viewing();
    let mut ahead = Ahead::default();
    ahead.pump(&app);
    assert!(ahead.reader.is_none(), "nothing before the picture itself");
    finish_reading(&mut app);
    ahead.pump(&app);
    ahead.pump(&app);
    ahead.reader.take().unwrap().join().unwrap();
    let mut read = names(&ahead.memory);
    read.reverse();
    assert_eq!(read, image::neighbours(&app));
    assert_eq!(read, ["c.png", "a.png"].map(|name| dir.path().join(name)));
    ahead.forget();
    assert_eq!(names(&ahead.memory), Vec::<PathBuf>::new());
}

#[test]
fn a_busy_reader_is_not_joined_by_another() {
    let (_dir, mut app) = viewing();
    finish_reading(&mut app);
    let (release, held) = std::sync::mpsc::channel::<()>();
    let mut ahead = Ahead {
        reader: Some(std::thread::spawn(move || {
            // Ends when `release` is dropped; the limit only stops a failed test.
            let _ended = held.recv_timeout(Duration::from_secs(5));
        })),
        ..Ahead::default()
    };
    ahead.pump(&app);
    assert_eq!(ahead.around, None);
    drop(release);
    app.close_overlay();
    assert_eq!(image::neighbours(&app), Vec::<PathBuf>::new());
}
