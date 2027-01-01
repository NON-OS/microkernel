// NONOS Operating System (AGPL-3.0-or-later)
//! Reading what firmware left changes nothing of the reset after it, and a
//! reset that did not end is not read for it.

use crate::dart::set::{DartSet, Unit};
use crate::dart::unit::Dart;
use crate::dart_left_tests::{left_live, model, was, A, WAS};
use crate::dart_unit_model::{Op, Regs};

#[test]
fn a_reset_that_stuck_is_not_taken_for_what_firmware_left() {
    let (r, mut t) = (left_live(), model());
    let mut s = DartSet::new(vec![Unit::probe(A, &r).unwrap()]);
    let d = s.allocate().unwrap();
    r.busy_reads.set(u32::MAX);
    assert!(s.attach(d, A, 7, &mut t).is_err());
    r.busy_reads.set(1);
    s.attach(d, A, 7, &mut t).unwrap();
    assert!(WAS.iter().all(|&(sid, want)| was(&s, A, sid) == Some(want)));
}

#[test]
fn the_reset_writes_what_it_writes_without_the_reading() {
    let (read, plain, mut t) = (left_live(), left_live(), model());
    let mut s = DartSet::new(vec![Unit::probe(A, &read).unwrap()]);
    let d = s.allocate().unwrap();
    s.attach(d, A, 7, &mut t).unwrap();
    let mut dart = Dart::reset(&plain).unwrap();
    dart.attach(7, &s.space(d).unwrap()).unwrap();
    let writes = |r: &Regs| -> Vec<Op> { r.log.borrow().clone() };
    assert_eq!(writes(&read), writes(&plain));
}
