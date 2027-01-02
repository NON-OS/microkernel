// NONOS Operating System (AGPL-3.0-or-later)
//! A DART no device uses may lose its power, and its registers with it: the
//! next device to attach finds it set up as the first did, and a DART that
//! does not answer is refused. One in use is never reset.

use crate::dart::regs::*;
use crate::dart::set::{DartSet, SetError, Unit};
use crate::dart::unit::DartError;
use crate::dart_left_tests::{model, A};
use crate::dart_unit_model::{Regs, P3_36};

fn firmware(r: &Regs) {
    r.set(tcr(3), TCR_TRANSLATE_ENABLE);
    r.set(ttbr(3), TTBR_VALID | (0x1234 << TTBR_ADDR_FIELD_SHIFT));
    r.set(enable_word(0), 0);
    r.set(ERROR_MASK, u32::MAX);
}

#[test]
fn a_dart_that_lost_its_registers_unused_is_set_up_for_the_next_device() {
    let (r, mut t) = (Regs::new(P3_36, 8), model());
    let mut s = DartSet::new(vec![Unit::probe(A, &r).unwrap()]);
    let d = s.allocate().unwrap();
    s.attach(d, A, 1, &mut t).unwrap();
    s.detach(d, A, 1).unwrap();
    firmware(&r);
    s.attach(d, A, 1, &mut t).unwrap();
    assert_eq!((r.get(tcr(3)), r.get(ttbr(3))), (0, 0), "no other stream translates");
    assert_eq!((r.get(enable_word(0)), r.get(ERROR_MASK)), (u32::MAX, 0));
    assert_eq!(r.get(tcr(1)), TCR_TRANSLATE_ENABLE);
}

#[test]
fn a_dart_that_does_not_answer_later_is_refused_with_no_write() {
    let (r, mut t) = (Regs::new(P3_36, 8), model());
    let mut s = DartSet::new(vec![Unit::probe(A, &r).unwrap()]);
    let d = s.allocate().unwrap();
    s.attach(d, A, 1, &mut t).unwrap();
    s.detach(d, A, 1).unwrap();
    r.log.borrow_mut().clear();
    r.set(PARAMS3, 0);
    assert!(matches!(s.attach(d, A, 1, &mut t), Err(SetError::Dart(DartError::Geometry(_)))));
    assert!(r.writes().is_empty());
    r.set(PARAMS3, P3_36);
    s.attach(d, A, 1, &mut t).unwrap();
}

#[test]
fn a_dart_in_use_by_any_domain_is_not_reset_for_another_device() {
    let (r, mut t) = (Regs::new(P3_36, 8), model());
    let mut s = DartSet::new(vec![Unit::probe(A, &r).unwrap()]);
    let (d, other) = (s.allocate().unwrap(), s.allocate().unwrap());
    s.attach(d, A, 1, &mut t).unwrap();
    r.log.borrow_mut().clear();
    s.attach(other, A, 2, &mut t).unwrap();
    s.detach(other, A, 2).unwrap();
    s.attach(other, A, 2, &mut t).unwrap();
    assert!(!r.writes().iter().any(|&(w, _)| w == ERROR_MASK || w == tcr(1)));
}

#[test]
fn a_stream_that_would_not_go_off_keeps_its_dart_from_a_reset() {
    let (r, mut t) = (Regs::new(P3_36, 8), model());
    let mut s = DartSet::new(vec![Unit::probe(A, &r).unwrap()]);
    let (d, other) = (s.allocate().unwrap(), s.allocate().unwrap());
    s.attach(d, A, 1, &mut t).unwrap();
    r.busy_reads.set(u32::MAX);
    assert!(s.detach(d, A, 1).is_err());
    r.busy_reads.set(1);
    r.log.borrow_mut().clear();
    s.attach(other, A, 2, &mut t).unwrap();
    assert!(!r.writes().iter().any(|&(w, _)| w == ERROR_MASK));
}
