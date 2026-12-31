//! Purpose: The kitty and sixel escape sequences and the pixels they hold.

use super::*;

fn frame(mode: Mode) -> Frame {
    build::frame(&key(mode, &[255, 0, 0, 255])).expect("frame")
}

#[test]
fn kitty_protocol_transmits_the_image_with_an_apc_sequence() {
    let frame = frame(Mode::Kitty);
    assert!(matches!(frame.protocol, Protocol::Kitty(_)));
    assert!(frame.transmit.starts_with("\x1b_G"), "{}", frame.transmit);
    // Stored and placed for Unicode placeholders, compressed.
    assert!(frame.transmit.contains("a=T,U=1,f=32,o=z,"));
    assert!(frame.transmit.ends_with("\x1b\\"));
}

#[test]
fn other_protocols_keep_their_whole_output_in_the_protocol() {
    for mode in [Mode::Halfblocks, Mode::Iterm2, Mode::Sixel] {
        assert_eq!(frame(mode).transmit, "", "{mode:?}");
    }
}

#[test]
fn kitty_image_ids_are_non_zero_and_reuse_two_slots_per_process() {
    assert_eq!(build::image_id(0, 0), 1);
    assert_eq!(build::image_id(0, 1), 2);
    assert_eq!(build::image_id(0, 2), 1);
    assert_eq!(build::image_id(0x0012_3456, 3), 0x0034_5602);
}

#[test]
fn sixel_protocol_is_a_dcs_sequence_inside_its_cleared_area() {
    let Protocol::Sixel(image) = frame(Mode::Sixel).protocol else {
        panic!("expected sixel protocol");
    };
    let (prefix, sequence) = image.data.split_once("\x1bP").expect("DCS");
    // As for iTerm2: no cursor movement may pass the last cleared row.
    assert!(prefix.starts_with("\x1b[8X"), "{prefix:?}");
    assert_eq!(prefix.matches("\x1b[1B").count(), 3);
    assert!(prefix.ends_with("\x1b[3A\x1b7"), "{prefix:?}");
    assert!(sequence.ends_with("\x1b\\\x1b8\x1b[1C"));
}

#[test]
fn graphics_are_sized_from_the_terminal_cell_and_sixel_from_whole_bands() {
    let bounds = |mode, cell| {
        let mut request = key(mode, &[255, 0, 0, 255]);
        request.cell = cell;
        build::bounds(&request)
    };
    assert_eq!(bounds(Mode::Kitty, (10, 20)), (80, 80));
    // Sixel rows come six pixels high and must not pass the area's last row.
    assert_eq!(bounds(Mode::Sixel, (10, 20)), (80, 78));
    assert_eq!(bounds(Mode::Sixel, (8, 16)), (64, 60));
    assert_eq!(bounds(Mode::Halfblocks, (8, 16)), (64, 64));
}

#[test]
fn a_protocol_that_cannot_encode_falls_back_to_half_blocks() {
    let request = key(Mode::Sixel, &[255, 0, 0, 255]);
    let fallback = build::or_halfblocks(None, &request).expect("fallback");
    assert!(matches!(fallback, Protocol::Halfblocks(_)));
}

#[test]
fn a_damaged_pixel_buffer_yields_no_frame() {
    for mode in [Mode::Halfblocks, Mode::Iterm2, Mode::Kitty, Mode::Sixel] {
        assert!(build::frame(&key(mode, &[1, 2, 3])).is_none(), "{mode:?}");
    }
}
