// NONOS Operating System (AGPL-3.0-or-later)
//! What firmware left a DART doing is read once, before the first reset, and
//! never again; and a DART not reset yet, or a stream it does not have, is
//! said to be nothing.

use std::collections::HashMap;

use crate::dart::left::{Held, Left, KEPT};
use crate::dart::regs::*;
use crate::dart::set::{DartSet, SetError, Unit};
use crate::dart::unit::DartError;
use crate::dart::was::{was_left, Was};
use crate::dart_table_tests::Model;
use crate::dart_unit_model::{Regs, P3_36};

pub const A: u32 = 0x100;
const LIVE: u32 = TTBR_VALID | 0x1234 << TTBR_ADDR_FIELD_SHIFT;

/// Stream 0 translating, 1 past the DART, 2 past it with the translate bit
/// set too, 3 with a table and off, 4 past the filter alone, 65 translating.
pub fn left_live() -> Regs {
    let r = Regs::new(P3_36, 80);
    for (sid, tcr_word, ttbr_word) in
        [(0, 1, LIVE), (1, 6, 0), (2, 3, 0), (3, 0, LIVE), (4, 4, 0), (65, 9, LIVE)]
    {
        r.set(tcr(sid), tcr_word);
        r.set(ttbr(sid), ttbr_word);
    }
    r
}

/// As the kernel asks, with no DART refused.
pub fn was(s: &DartSet<&Regs>, phandle: u32, sid: u8) -> Option<Was> {
    was_left(Some(s), &[], phandle, sid)
}

pub const WAS: [(u8, Was); 7] = [
    (0, Was::Translating),
    (1, Was::Bypass),
    (2, Was::Bypass),
    (3, Was::Off),
    (4, Was::Off),
    (5, Was::Off),
    (65, Was::Translating),
];

pub fn model() -> Model {
    Model { tables: HashMap::new(), left: 64 }
}

#[test]
fn each_stream_is_said_as_it_was_before_the_reset_and_after_it() {
    let (r, mut t) = (left_live(), model());
    let mut s = DartSet::new(vec![Unit::probe(A, &r).unwrap()]);
    let d = s.allocate().unwrap();
    assert_eq!(was(&s, A, 0), None, "not read before it is taken");
    s.attach(d, A, 7, &mut t).unwrap();
    for (sid, want) in WAS {
        assert_eq!(was(&s, A, sid), Some(want), "stream {sid}");
    }
    assert_eq!((was(&s, A, 79), was(&s, A, 80)), (Some(Was::Off), None));
    assert_eq!(was(&s, A + 1, 0), None, "no such DART");
    assert_eq!((r.get(tcr(0)), r.get(ttbr(0))), (0, 0), "nothing of it is kept alive");
    // A second device, and a first one gone, change nothing of it.
    s.attach(d, A, 0, &mut t).unwrap();
    s.detach(d, A, 0).unwrap();
    assert_eq!(was(&s, A, 7), Some(Was::Off), "not as the driver has it now");
    assert_eq!(was(&s, A, 0), Some(Was::Translating));
}

#[test]
fn the_raw_words_are_kept_as_read_and_the_reading_writes_nothing() {
    let r = left_live();
    r.set(PROTECT, 0xf0);
    let left = Left::read(&&r, 80);
    assert!(r.log.borrow().is_empty());
    let want = [(0, 1, true), (1, 6, false), (2, 3, false), (3, 0, true), (4, 4, false)];
    for ((stream, tcr, live), held) in want.into_iter().zip(left.held) {
        assert_eq!(held, Some(Held { stream, tcr, ttbr: live.then_some(LIVE) }));
    }
    assert_eq!(left.held.iter().flatten().count(), 6);
    assert_eq!((left.protect, left.more), (0xf0, 0));
    for sid in 0..80 {
        r.set(tcr(sid), 1);
    }
    let all = Left::read(&&r, 80);
    assert_eq!((all.held.iter().flatten().count(), all.more), (KEPT, 80 - KEPT as u32));
    assert!((0..80).all(|sid| all.was(sid) == Some(Was::Translating)), "past those kept too");
}

#[test]
fn a_clean_dart_was_off_and_a_locked_one_is_locked_and_untouched() {
    let (clean, locked, mut t) = (Regs::new(P3_36, 8), left_live(), model());
    locked.set(PROTECT, PROTECT_TTBR_TCR);
    assert_eq!(Unit::probe(A + 1, &locked).err(), Some(DartError::Locked));
    let mut s = DartSet::new(vec![Unit::probe(A, &clean).unwrap()]);
    let untaken = [(A + 1, Was::Locked)];
    let d = s.allocate().unwrap();
    s.attach(d, A, 0, &mut t).unwrap();
    assert!((0..8).all(|sid| was(&s, A, sid) == Some(Was::Off)));
    assert_eq!(s.left(A).unwrap().held, [None; KEPT]);
    assert_eq!(was_left(Some(&s), &untaken, A, 0), Some(Was::Off));
    for set in [Some(&s), None] {
        assert_eq!(was_left(set, &untaken, A + 1, 0), Some(Was::Locked));
    }
    assert_eq!(was_left(None::<&DartSet<&Regs>>, &untaken, A, 0), None, "none in service");
    assert_eq!(s.attach(d, A + 1, 0, &mut t), Err(SetError::NoUnit));
    assert!(locked.log.borrow().is_empty());
    assert_eq!(Left::read(&&locked, 80).was(0), Some(Was::Locked));
}
