// NONOS Operating System (AGPL-3.0-or-later)
//! The DARTs a boot refused: each is named once, with those that read the
//! same words, in the order the tree describes them.

use crate::dart::refused::Refused;

const OFF: [u32; 3] = [0, 0, 0];
const LOCKED: [u32; 3] = [(42 << 24) | (42 << 16), 16, 1];

#[test]
fn darts_that_read_the_same_are_one_group_and_none_is_left_out() {
    let mut r = Refused::default();
    let words = |i: u64| if i.is_multiple_of(3) { LOCKED } else { OFF };
    (0..36).for_each(|i| r.add(i, words(i)));
    assert_eq!(r.0.iter().map(|g| g.words).collect::<Vec<_>>(), [LOCKED, OFF]);
    for g in &r.0 {
        let want: Vec<_> = (0..36).filter(|&i| words(i) == g.words).collect();
        assert_eq!(g.bases, want);
    }
}

#[test]
fn one_differing_word_is_a_group_of_its_own() {
    let mut r = Refused::default();
    let near = [[1, 2, 0], [1, 2, 1], [1, 3, 0], [2, 2, 0]];
    near.iter().zip(0..).for_each(|(&w, base)| r.add(base, w));
    assert_eq!(r.0.len(), near.len());
}

#[test]
fn the_first_is_the_first_dart_refused() {
    let mut r = Refused::default();
    assert_eq!(r.first(), None);
    r.add(7, OFF);
    r.add(3, LOCKED);
    r.add(1, OFF);
    assert_eq!(r.first(), Some((7, OFF)));
}
