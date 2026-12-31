//! Exercise sizing and restoration without changing the developer's console.

use super::*;
use std::sync::mpsc;

fn sample() -> FontInfo {
    FontInfo {
        dwFontSize: COORD { X: 8, Y: 16 },
        FontWeight: 700,
        FaceName: [65; 32],
        ..FontInfo::default()
    }
}

impl ConsoleFont {
    pub(crate) fn recording() -> (Self, mpsc::Receiver<FontInfo>) {
        let (tx, rx) = mpsc::channel();
        let font = Self::new(
            sample(),
            NonZeroU32::new(96).unwrap(),
            Box::new(move |info| {
                tx.send(*info).unwrap();
                Ok(())
            }),
        );
        (font, rx)
    }
}

#[test]
fn test_apply_preserves_face_and_restores_exact_dimensions_on_drop() {
    let (mut font, events) = ConsoleFont::recording();
    assert_eq!(font.original_points(), 12);
    font.apply(Some(16)).unwrap();
    font.apply(Some(16)).unwrap();
    drop(font);
    let resized = events.recv().unwrap();
    assert_eq!(resized.dwFontSize.Y, 21);
    assert_eq!(resized.dwFontSize.X, 0);
    assert_eq!(resized.FaceName, sample().FaceName);
    assert_eq!(resized.FontWeight, 700);
    let restored = events.recv().unwrap();
    assert_eq!(restored.dwFontSize.Y, 16);
    assert_eq!(restored.dwFontSize.X, 8);
    assert!(events.try_recv().is_err());
}

#[test]
fn test_no_console_write_when_no_change_was_requested() {
    let (mut font, events) = ConsoleFont::recording();
    font.apply(None).unwrap();
    font.apply(Some(12)).unwrap();
    for outside in [0, 7, 37, u16::MAX] {
        assert_eq!(
            font.apply(Some(outside)).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
    drop(font);
    assert!(events.try_recv().is_err());
}

#[test]
fn test_explicit_reset_avoids_a_second_restore_on_drop() {
    let (mut font, events) = ConsoleFont::recording();
    font.apply(Some(8)).unwrap();
    font.apply(None).unwrap();
    drop(font);
    assert_eq!(
        events
            .into_iter()
            .map(|f| f.dwFontSize.Y)
            .collect::<Vec<_>>(),
        [11, 16]
    );
}

#[test]
fn test_failed_resize_is_not_marked_as_applied() {
    let mut font = ConsoleFont::new(
        sample(),
        NonZeroU32::new(144).unwrap(),
        Box::new(|info| {
            assert_eq!(info.dwFontSize.Y, 72);
            Err(io::ErrorKind::PermissionDenied.into())
        }),
    );
    assert_eq!(font.original_points(), 8);
    for _ in 0..2 {
        assert_eq!(
            font.apply(Some(36)).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
    }
    font.apply(None).unwrap();
}

#[test]
fn test_height_rejects_an_unrepresentable_pixel_count() {
    assert!(pixel_height(36, NonZeroU32::MAX).is_err());
}

impl ConsoleFont {
    pub(crate) fn fixture() -> Self {
        Self::new(sample(), NonZeroU32::new(96).unwrap(), Box::new(|_| Ok(())))
    }
}

#[test]
fn capture_and_restore_use_the_same_buffer() {
    let dpi = visible_dpi(true, 96).unwrap();
    assert!(visible_dpi(true, 0).is_err());
    assert!(visible_dpi(false, 96).is_err());
    let mut font = ConsoleFont::capture_with(
        dpi,
        |_, info| {
            assert_eq!(usize::try_from(info.cbSize).unwrap(), size_of::<FontInfo>());
            *info = sample();
            1
        },
        |_, info| {
            assert!([16, 24].contains(&info.dwFontSize.Y));
            1
        },
    )
    .unwrap();
    assert_eq!(font.original_points(), 12);
    font.apply(Some(18)).unwrap();
    font.apply(None).unwrap();
    assert!(ConsoleFont::capture_with(dpi, |_, _| 0, write_font).is_err());
}

#[test]
fn win32_rejects_an_ordinary_file_as_a_screen_buffer() {
    let handle = OwnedHandle::from(tempfile::tempfile().unwrap());
    let mut info = sample();
    info.cbSize = u32::try_from(size_of::<FontInfo>()).unwrap();
    assert_eq!(read_font(&handle, &mut info), 0);
    assert_eq!(write_font(&handle, &info), 0);
}
