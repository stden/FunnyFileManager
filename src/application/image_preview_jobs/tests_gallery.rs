//! The gallery loads the thumbnails on screen, made small on the worker.

use super::*;
use crate::models::{Gallery, Grid, Panel};
use crate::ops::viewer::image;
use std::time::{Duration, Instant};

const GRID: Grid = Grid {
    columns: 2,
    rows: 1,
};

/// Three pictures with the gallery open on the first of two screens.
fn fixture() -> (tempfile::TempDir, App) {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.png", "b.png", "c.png"] {
        std::fs::write(dir.path().join(name), b"x").unwrap();
    }
    let panel = Panel::new(dir.path().to_path_buf()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    image::show(&mut app, &dir.path().join("a.png"));
    assert!(image::open_gallery(&mut app));
    gallery(&app).set_grid(GRID);
    (dir, app)
}

fn gallery(app: &App) -> &Gallery {
    app.get_viewer().unwrap().gallery.as_ref().unwrap()
}

fn decode(path: &Path) -> Result<DecodedImage, String> {
    if path.ends_with("b.png") {
        return Err("broken".to_owned());
    }
    Ok(DecodedImage {
        width: 288,
        height: 64,
        format: "PNG",
        size: 1,
        pixels: Arc::from(vec![9; 288 * 64 * 4]),
    })
}

#[test]
fn the_gallery_loads_small_pictures_and_reports_broken_ones() {
    let (dir, mut app) = fixture();
    let mut jobs = ImagePreviewJobs::with_decoder(decode);
    let until = Instant::now() + Duration::from_secs(5);
    while !matches!(
        gallery(&app).tiles(),
        [ImageState::Ready(_), ImageState::Failed(_)]
    ) {
        jobs.pump(&mut app);
        assert!(Instant::now() < until, "the thumbnails were not loaded");
        std::thread::yield_now();
    }
    let [ImageState::Ready(image), _] = gallery(&app).tiles() else {
        panic!("two tiles");
    };
    assert_eq!((image.width(), image.height()), (144, 32));
    let mut hidden = gallery(&app).clone();
    let hidden = hidden.thumbnail_mut(&dir.path().join("c.png"));
    assert_eq!(hidden, Some(&mut ImageState::Pending));
}

#[test]
fn closing_the_gallery_frees_its_frames_and_drops_late_thumbnails() {
    let (_dir, mut app) = fixture();
    let mut jobs = ImagePreviewJobs::with_decoder(decode);
    jobs.pump(&mut app);
    assert!(has_ready_image(&app));
    app.close_overlay();
    assert!(!has_ready_image(&app));
    let until = Instant::now() + Duration::from_secs(5);
    while jobs.thumbnails.is_busy() {
        assert_eq!(jobs.pump(&mut app), Redraw::Unchanged);
        assert!(Instant::now() < until, "a worker never ended");
        std::thread::yield_now();
    }
}

#[test]
fn a_worker_that_cannot_start_or_stops_leaves_a_failed_tile() {
    let (_dir, mut app) = fixture();
    FORCE_SPAWN_FAILURE.set(true);
    let mut jobs = ImagePreviewJobs::with_decoder(decode);
    assert_eq!(jobs.pump(&mut app), Redraw::Needed);
    FORCE_SPAWN_FAILURE.set(false);
    let failed = |tile: &ImageState| matches!(tile, ImageState::Failed(_));
    assert!(gallery(&app).tiles().iter().all(failed));

    let (_dir, mut app) = fixture();
    let mut jobs = ImagePreviewJobs::default();
    jobs.thumbnails.stopped_for_test(&mut app);
    assert_eq!(jobs.pump(&mut app), Redraw::Needed);
    assert!(gallery(&app).tiles().iter().any(failed));
}
