// NONOS Operating System (AGPL-3.0-or-later)
//! A device behind two DARTs, as a USB controller of an M5 is: both walk one
//! set of tables or the device gets no domain; an unmapped page is flushed in
//! both; and a flush that sticks in either turns the device off in both.

use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::regs::*;
use crate::dart::set::{DartSet, SetError, Unit};
use crate::dart::set_domain::MAX_UNITS;
use crate::dart::unit::DartError;
use crate::dart_table_tests::Model;
use crate::dart_unit_model::{Op, Regs, P3_36, P3_42, RW};

const PA: u64 = 0x9_0000_0000;
const A: u32 = 0x100;
const B: u32 = 0x101;

fn model() -> Model {
    Model { tables: HashMap::new(), left: 64 }
}

fn set(regs: &[Regs]) -> DartSet<&Regs> {
    DartSet::new((A..).zip(regs).map(|(p, r)| Unit::probe(p, r).unwrap()).collect())
}

fn flushed(r: &Regs, sid: u8) -> usize {
    r.log.borrow().iter().filter(|o| **o == Op::Write(TLB_CMD, tlb_flush(sid))).count()
}

fn on(r: &Regs, sid: u8) -> bool {
    r.get(tcr(sid)) & TCR_TRANSLATE_ENABLE != 0
}

/// Stream 0 of the first DART and stream 1 of the second in one domain.
fn pair<'a>(regs: &'a [Regs], t: &mut Model) -> (DartSet<&'a Regs>, usize) {
    let mut s = set(regs);
    let d = s.allocate().unwrap();
    s.attach(d, A, 0, t).unwrap();
    s.attach(d, B, 1, t).unwrap();
    (s, d)
}

#[test]
fn both_darts_walk_one_root_and_an_unmapped_page_is_flushed_in_both() {
    let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
    let (mut s, d) = pair(&regs, &mut t);
    assert!(on(&regs[0], 0) && on(&regs[1], 1));
    assert_eq!(regs[0].get(ttbr(0)), regs[1].get(ttbr(1)), "one root");
    assert_ne!(regs[0].get(ttbr(0)), 0);
    regs.iter().for_each(|r| r.log.borrow_mut().clear());
    s.map(d, (0, PA, PAGE), RW, &mut t).unwrap();
    assert!(regs.iter().all(|r| r.log.borrow().contains(&Op::Barrier)), "stored before use");
    s.unmap(d, 0, PAGE, &mut t).unwrap();
    assert_eq!((flushed(&regs[0], 0), flushed(&regs[1], 1)), (1, 1));
}

#[test]
fn a_dart_of_another_walk_is_refused_without_a_write() {
    for other in [P3_42, (36 << 24) | (36 << 16)] {
        let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(other, 8)], model());
        let mut s = set(&regs);
        let d = s.allocate().unwrap();
        s.attach(d, A, 0, &mut t).unwrap();
        assert_eq!(s.attach(d, B, 1, &mut t), Err(SetError::OtherUnit), "{other:#x}");
        assert!(regs[1].log.borrow().is_empty());
    }
}

#[test]
fn a_second_dart_that_sticks_leaves_its_stream_off() {
    let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
    let mut s = set(&regs);
    let d = s.allocate().unwrap();
    s.attach(d, A, 0, &mut t).unwrap();
    regs[1].busy_reads.set(u32::MAX);
    assert_eq!(s.attach(d, B, 1, &mut t), Err(SetError::Dart(DartError::FlushStuck(0))));
    assert!(!on(&regs[1], 1), "its reset stuck");
    regs[1].busy_reads.set(1);
    let other = s.allocate().unwrap();
    s.attach(other, B, 5, &mut t).unwrap();
    regs[1].busy_reads.set(u32::MAX);
    assert_eq!(s.attach(d, B, 1, &mut t), Err(SetError::Dart(DartError::FlushStuck(1))));
    assert!(!on(&regs[1], 1), "its attach stuck");
    s.detach(d, A, 0).unwrap();
    assert!(!on(&regs[0], 0), "the claim takes the first stream back out");
}

#[test]
fn a_flush_stuck_in_either_dart_turns_the_device_off_in_both() {
    for stuck in 0..2 {
        let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
        let (mut s, d) = pair(&regs, &mut t);
        s.map(d, (0, PA, 2 * PAGE), RW, &mut t).unwrap();
        regs.iter().for_each(|r| r.log.borrow_mut().clear());
        regs[stuck].busy_reads.set(u32::MAX);
        let sid = stuck as u8;
        assert_eq!(
            s.unmap(d, 0, 2 * PAGE, &mut t),
            Err(SetError::Dart(DartError::FlushStuck(sid)))
        );
        assert!(flushed(&regs[0], 0) > 0 && flushed(&regs[1], 1) > 0, "each was tried");
        assert!(!on(&regs[0], 0) && !on(&regs[1], 1), "{stuck}: no stream is left on");
        assert_eq!(s.map(d, (4 * PAGE, PA, PAGE), RW, &mut t), Err(SetError::Failed));
        assert_eq!(s.attach(d, A, 3, &mut t), Err(SetError::Failed));
        assert!(s.unmap(d, PAGE, PAGE, &mut t).is_err(), "nor is a page given back yet");
        assert!(s.free(d, &mut t).is_err());
        assert!(t.tables.values().all(|v| !v.is_empty()), "no table freed");
        regs[stuck].busy_reads.set(1);
        s.free(d, &mut t).unwrap();
        assert!(t.tables.values().all(Vec::is_empty));
    }
}

#[test]
fn a_map_whose_rollback_sticks_turns_the_device_off() {
    let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
    let (mut s, d) = pair(&regs, &mut t);
    s.map(d, (PAGE, PA, PAGE), RW, &mut t).unwrap();
    regs[1].busy_reads.set(u32::MAX);
    assert_eq!(s.map(d, (0, PA, 2 * PAGE), RW, &mut t), Err(SetError::Stranded));
    assert!(!on(&regs[0], 0) && !on(&regs[1], 1));
}

#[test]
fn a_free_that_sticks_on_one_dart_still_turns_the_other_off() {
    let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
    let (mut s, d) = pair(&regs, &mut t);
    regs[0].busy_reads.set(u32::MAX);
    assert_eq!(s.free(d, &mut t), Err(SetError::Dart(DartError::FlushStuck(0))));
    assert!(!on(&regs[0], 0) && !on(&regs[1], 1));
    assert!(t.tables.values().all(|v| !v.is_empty()), "no table freed");
}

#[test]
fn a_stream_whose_detach_stuck_still_holds_an_unmapped_page() {
    let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
    let (mut s, d) = pair(&regs, &mut t);
    s.map(d, (0, PA, PAGE), RW, &mut t).unwrap();
    regs[1].busy_reads.set(u32::MAX);
    s.detach(d, B, 1).unwrap_err();
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), Err(SetError::Dart(DartError::FlushStuck(1))));
}

#[test]
fn a_domain_serves_so_many_darts_and_one_left_gives_its_place_back() {
    let regs: Vec<_> = (0..=MAX_UNITS).map(|_| Regs::new(P3_36, 8)).collect();
    let mut t = model();
    let mut s = set(&regs);
    let d = s.allocate().unwrap();
    let last = A + MAX_UNITS as u32;
    for phandle in A..last {
        s.attach(d, phandle, 0, &mut t).unwrap();
    }
    assert_eq!(s.attach(d, last, 0, &mut t), Err(SetError::OtherUnit));
    assert!(regs[MAX_UNITS].log.borrow().is_empty(), "refused without a write");
    s.detach(d, B, 0).unwrap();
    s.attach(d, last, 0, &mut t).unwrap();
    assert!(on(&regs[MAX_UNITS], 0) && !on(&regs[1], 0));
}

/// Where in `r`'s log stream `sid` was first flushed, and first turned off.
fn flush_then_off(r: &Regs, sid: u8) -> (Option<usize>, Option<usize>) {
    let log = r.log.borrow();
    let flush = log.iter().position(|o| *o == Op::Write(TLB_CMD, tlb_flush(sid)));
    let off = log.iter().position(|o| *o == Op::Write(tcr(sid), 0));
    (flush, off)
}

#[test]
fn a_flush_stuck_in_the_first_dart_is_still_asked_of_the_second_before_it_goes_off() {
    let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
    let (mut s, d) = pair(&regs, &mut t);
    s.map(d, (0, PA, PAGE), RW, &mut t).unwrap();
    regs.iter().for_each(|r| r.log.borrow_mut().clear());
    regs[0].busy_reads.set(u32::MAX);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), Err(SetError::Dart(DartError::FlushStuck(0))));
    let (flush, off) = flush_then_off(&regs[1], 1);
    assert!(flush.is_some() && off.is_some() && flush < off, "{flush:?} then {off:?}");
    regs[0].busy_reads.set(1);
    s.free(d, &mut t).unwrap();
}

#[test]
fn a_stream_stuck_on_a_dart_leaves_the_next_stream_of_the_root_flushed_before_it_goes_off() {
    let (regs, mut t) = ([Regs::new(P3_36, 8)], model());
    let mut s = set(&regs);
    let d = s.allocate().unwrap();
    s.attach(d, A, 0, &mut t).unwrap();
    s.attach(d, A, 2, &mut t).unwrap();
    s.map(d, (0, PA, PAGE), RW, &mut t).unwrap();
    regs[0].log.borrow_mut().clear();
    regs[0].busy_reads.set(u32::MAX);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), Err(SetError::Dart(DartError::FlushStuck(0))));
    let (flush, off) = flush_then_off(&regs[0], 2);
    assert!(flush.is_some() && off.is_some() && flush < off, "{flush:?} then {off:?}");
    regs[0].busy_reads.set(1);
    s.free(d, &mut t).unwrap();
}
