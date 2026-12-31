//! Purpose: Whatever a walk leaves out is counted.

use super::*;

#[test]
fn what_cannot_be_listed_or_read_is_counted() {
    let broken = || io::Error::other("unreadable");
    let mut gaps = Gaps::default();
    let entries = gaps.listed(Ok([Ok(1), Err(broken()), Ok(2)].into_iter()));
    assert_eq!(entries, [1, 2]);
    let none = gaps.listed(Err::<std::iter::Empty<io::Result<u8>>, _>(broken()));
    assert_eq!(none, Vec::<u8>::new());
    assert_eq!(gaps.skipped, 2);
}

#[test]
fn a_binary_file_is_not_a_gap() {
    let mut gaps = Gaps::default();
    gaps.unread(&io::Error::from(io::ErrorKind::InvalidData));
    assert!(gaps.complete());
    gaps.unread(&io::Error::from(io::ErrorKind::PermissionDenied));
    assert_eq!(gaps.skipped, 1);
}

#[test]
fn only_an_object_answer_carries_the_report() {
    let mut answer = Value::Null;
    Gaps::default().report(&mut answer);
    assert_eq!(answer, Value::Null);
}
