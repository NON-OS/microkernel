// NONOS Operating System (AGPL-3.0-or-later)
//! Which suit of a firmware file the driver takes, as `rtw89_mfw_recognize`
//! chooses, on containers built here: of the wanted type, not an MP
//! build, not empty, at a cut at or below the chip's, the highest such;
//! the CE suit before the normal one; and a file without the container's
//! signature is one normal suit, and nothing else.

use crate::fw::mfw::{select, select_normal, MFW_SIG, TYPE_NORMAL, TYPE_NORMAL_CE};

/// A container of `(cut, type, mp, size)` entries, each suit filled with
/// its entry's index.
fn file(entries: &[(u8, u8, u8, usize)]) -> Vec<u8> {
    let mut f = vec![0u8; 16 + 16 * entries.len()];
    (f[0], f[1]) = (MFW_SIG, entries.len() as u8);
    for (i, &(cv, kind, mp, size)) in entries.iter().enumerate() {
        let (e, at) = (16 + 16 * i, f.len() as u32);
        (f[e], f[e + 1], f[e + 2]) = (cv, kind, mp);
        f[e + 4..e + 8].copy_from_slice(&at.to_le_bytes());
        f[e + 8..e + 12].copy_from_slice(&(size as u32).to_le_bytes());
        f.extend(core::iter::repeat_n(i as u8, size));
    }
    f
}

fn picked(f: &[u8], kind: u8, cv: u8) -> Option<u8> {
    select(f, kind, cv).map(|s| f[s.offset])
}

#[test]
fn the_highest_cut_at_or_below_the_chips_is_taken() {
    let f = file(&[(0, TYPE_NORMAL, 0, 8), (2, TYPE_NORMAL, 0, 8), (1, TYPE_NORMAL, 0, 8)]);
    assert_eq!(picked(&f, TYPE_NORMAL, 2), Some(1), "cut 2");
    assert_eq!(picked(&f, TYPE_NORMAL, 1), Some(2), "cut 1");
    assert_eq!(picked(&f, TYPE_NORMAL, 7), Some(1), "cut 2, the highest listed");
}

#[test]
fn mp_empty_and_other_type_entries_are_passed_over() {
    let f = file(&[(0, TYPE_NORMAL, 0, 8), (1, TYPE_NORMAL, 1, 8), (1, TYPE_NORMAL, 0, 0)]);
    assert_eq!(picked(&f, TYPE_NORMAL, 1), Some(0), "the MP and empty cut 1 passed over");
    let f = file(&[(0, 7, 0, 8)]);
    assert_eq!(select(&f, TYPE_NORMAL, 3), None, "a type 7 suit is no normal one");
}

#[test]
fn the_ce_suit_comes_before_the_normal_one() {
    let f = file(&[(0, TYPE_NORMAL, 0, 8), (0, TYPE_NORMAL_CE, 0, 8)]);
    assert_eq!(select_normal(&f, 0).map(|s| f[s.offset]), Some(1));
    let f = file(&[(0, TYPE_NORMAL, 0, 8)]);
    assert_eq!(select_normal(&f, 0).map(|s| f[s.offset]), Some(0), "none: the normal");
}

#[test]
fn a_bare_file_is_one_normal_suit_only() {
    let bare = vec![0x5au8; 40];
    let s = select(&bare, TYPE_NORMAL, 0).expect("the whole file");
    assert_eq!((s.offset, s.size), (0, 40));
    assert_eq!(select(&bare, TYPE_NORMAL_CE, 0), None, "a bare file holds no CE suit");
}
