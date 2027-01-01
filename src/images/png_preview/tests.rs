//! Verify preview sizing and pixel aggregation at the limits.
use super::*;

#[test]
fn large_screenshot_plan_limits_source_and_preview_independently() {
    let screenshot = plan(5120, 20_162).unwrap().unwrap();
    assert_eq!(
        (screenshot.width, screenshot.height, screenshot.scale),
        (1707, 6721, 3)
    );
    assert!(plan(4096, 4096).unwrap().is_none());
    assert_eq!(plan(5000, 5000).unwrap().unwrap().scale, 2);
    assert_eq!(plan(65_536, 2048).unwrap().unwrap().scale, 4);
    assert!(plan(65_537, 1).is_err());
    assert!(plan(65_536, 2049).is_err());
}

#[test]
fn preview_steps_up_only_when_rounded_output_exceeds_the_pixel_budget() {
    let exact = plan(8192, 6144).unwrap().unwrap();
    assert_eq!(
        u64::from(exact.width) * u64::from(exact.height),
        PREVIEW_PIXELS
    );
    assert_eq!(exact.scale, 2);
    for (width, height) in [(8193, 6144), (8192, 6145)] {
        let next = plan(width, height).unwrap().unwrap();
        assert_eq!(next.scale, 3);
        assert!(u64::from(next.width) * u64::from(next.height) <= PREVIEW_PIXELS);
    }
}

#[test]
fn incomplete_or_unknown_samples_do_not_contribute_color_or_alpha() {
    let mut block = filter::Block::default();
    block.add(&[1, 2, 3], 4);
    block.add(&[1, 2, 3, 4, 5], 5);
    assert_eq!(block.rgba(), [0; 4]);
    block.add(&[20, 40, 60, 120], 4);
    assert_eq!(block.rgba(), [20, 40, 60, 120]);
}
