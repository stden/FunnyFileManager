//! Purpose: Exact-case whole-word boundaries on the ASCII search fast path.

use super::*;

#[test]
fn ascii_exact_whole_words_skips_partial_word_matches_both_directions() {
    let fwd = with("foo", |s| {
        s.case = Case::Match;
        s.words = WordMatch::WholeWords;
    });
    assert_eq!(
        fwd.find(&lines(&["foobar foo"]), Caret::new(0, 0)),
        Some(Caret::new(0, 7))
    );
    assert_eq!(fwd.find(&lines(&["foobar"]), Caret::new(0, 0)), None);

    let back = with("foo", |s| {
        s.case = Case::Match;
        s.words = WordMatch::WholeWords;
        s.direction = Direction::Backward;
    });
    assert_eq!(
        back.find(&lines(&["foo foobar"]), Caret::new(0, 10)),
        Some(Caret::new(0, 0))
    );
    assert_eq!(back.find(&lines(&["foobar"]), Caret::new(0, 6)), None);
}
