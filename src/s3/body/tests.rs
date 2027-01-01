//! Purpose: A body is returned whole up to the limit and refused past it.

use super::*;

fn read(limit: u64) -> Option<Vec<u8>> {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
        .block_on(read_limited(ByteStream::from_static(b"body"), limit))
        .expect("read")
}

#[test]
fn a_body_of_exactly_the_limit_is_returned_whole() {
    assert_eq!(read(4).as_deref(), Some(b"body".as_slice()));
}

#[test]
fn a_body_one_byte_past_the_limit_is_refused() {
    assert_eq!(read(3), None);
}
