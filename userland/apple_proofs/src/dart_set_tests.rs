// NONOS Operating System (AGPL-3.0-or-later)
//! The DARTs behind the IOMMU contract of the kernel, against models of their
//! registers and tables: a probe writes nothing; a DART is reset only for
//! its first device; a stream is that of one domain; maps
//! are whole 16 KiB pages after the first attach, all or none; an unmapped
//! page is flushed before unmap returns; and freeing a domain turns its
//! streams off before its tables go, or keeps both.

use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::pte::Access;
use crate::dart::regs::*;
use crate::dart::set::{DartSet, SetError, Unit};
use crate::dart::table::MapError;
use crate::dart::unit::DartError;
use crate::dart_table_tests::Model;
use crate::dart_unit_tests::{Op, Regs};

const P3: u32 = (42 << 24) | (36 << 16);
const RW: Access = Access { read: true, write: true, cached: true };

fn model() -> Model {
    Model { tables: HashMap::new(), left: 64 }
}

fn set<'a>(a: &'a Regs, b: &'a Regs) -> DartSet<&'a Regs> {
    DartSet::new(vec![Unit::probe(0x100, a).unwrap(), Unit::probe(0x101, b).unwrap()])
}

fn resets(r: &Regs) -> usize {
    r.log.borrow().iter().filter(|o| matches!(o, Op::Write(w, _) if *w == ERROR_MASK)).count()
}

#[test]
fn a_probe_writes_nothing_and_a_locked_dart_is_refused() {
    let (a, b) = (Regs::new(P3, 8), Regs::new(P3, 8));
    let s = set(&a, &b);
    assert!(a.log.borrow().is_empty() && b.log.borrow().is_empty());
    assert!(s.translates(0x100, 7) && !s.translates(0x100, 8) && !s.translates(0x102, 0));
    b.set(PROTECT, PROTECT_TTBR_TCR);
    assert_eq!(Unit::probe(0x101, &b).err(), Some(DartError::Locked));
}

#[test]
fn a_dart_is_reset_for_its_first_device_only_and_a_stream_is_one_domains() {
    let (a, b, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    let mut s = set(&a, &b);
    let d = s.allocate().unwrap();
    s.attach(d, 0x100, 2, &mut t).unwrap();
    s.attach(d, 0x100, 3, &mut t).unwrap();
    assert_eq!((resets(&a), resets(&b)), (1, 0));
    assert_eq!(s.attach(d, 0x102, 2, &mut t), Err(SetError::NoUnit));
    assert_eq!(s.attach(d, 0x100, 8, &mut t), Err(SetError::Dart(DartError::NoStream(8))));
    let other = s.allocate().unwrap();
    assert_eq!(s.attach(other, 0x100, 3, &mut t), Err(SetError::Held));
    s.attach(other, 0x101, 3, &mut t).unwrap();
    s.detach(d, 0x100, 3).unwrap();
    s.detach(other, 0x100, 2).unwrap();
    assert_eq!(a.get(tcr(2)), TCR_TRANSLATE_ENABLE, "another domain's stream stays");
    assert_eq!(a.get(tcr(3)), 0);
}

#[test]
fn a_dart_firmware_left_running_sees_no_write_while_another_serves_a_device() {
    let (used, panel, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    panel.set(tcr(0), TCR_TRANSLATE_ENABLE);
    panel.set(ttbr(0), TTBR_VALID | (0x1234 << TTBR_ADDR_FIELD_SHIFT));
    let mut s = set(&used, &panel);
    let d = s.allocate().unwrap();
    s.attach(d, 0x100, 0, &mut t).unwrap();
    s.map(d, (0, 0x9_0000_0000, PAGE), RW, &mut t).unwrap();
    s.unmap(d, 0, PAGE, &mut t).unwrap();
    s.detach(d, 0x100, 0).unwrap();
    s.free(d, &mut t).unwrap();
    assert!(!used.writes().is_empty());
    assert!(panel.log.borrow().is_empty(), "the panel keeps its stream and its tables");
}

#[test]
fn maps_are_whole_pages_after_the_first_attach_and_all_or_none() {
    let (a, b, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    let mut s = set(&a, &b);
    let d = s.allocate().unwrap();
    assert_eq!(s.map(d, (0, 0x9_0000_0000, PAGE), RW, &mut t), Err(SetError::Unbound));
    s.attach(d, 0x100, 1, &mut t).unwrap();
    for bad in [(0x1000, 0x9_0000_0000, PAGE), (0, 0x9_0000_1000, PAGE), (0, 0x9_0000_0000, 0)] {
        assert_eq!(s.map(d, bad, RW, &mut t), Err(SetError::Unaligned));
    }
    s.map(d, (2 * PAGE, 0x9_0000_8000, PAGE), RW, &mut t).unwrap();
    let r = s.map(d, (0, 0x9_0000_0000, 3 * PAGE), RW, &mut t);
    assert_eq!(r, Err(SetError::Map(MapError::Mapped)));
    let space = s.space(d).unwrap();
    assert_eq!(space.translate(&mut t, 0), None, "the pages before it came back out");
    assert_eq!(space.translate(&mut t, 2 * PAGE + 8), Some((0x9_0000_8008, RW)));
    let last = a.log.borrow().last().copied();
    assert_eq!(last, Some(Op::Write(TLB_CMD, tlb_flush(1))), "the rollback ends flushed");
}

#[test]
fn an_unmapped_page_is_flushed_before_unmap_returns() {
    let (a, b, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    let mut s = set(&a, &b);
    let d = s.allocate().unwrap();
    s.attach(d, 0x100, 4, &mut t).unwrap();
    s.map(d, (0, 0x9_0000_0000, 2 * PAGE), RW, &mut t).unwrap();
    a.log.borrow_mut().clear();
    s.unmap(d, 0, 2 * PAGE, &mut t).unwrap();
    let flushes = a.log.borrow().iter().filter(|o| **o == Op::Write(TLB_CMD, tlb_flush(4))).count();
    assert_eq!(flushes, 2);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), Err(SetError::NotMapped));
    s.map(d, (0, 0x9_0000_0000, PAGE), RW, &mut t).unwrap();
    a.busy_reads.set(u32::MAX);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), Err(SetError::Dart(DartError::FlushStuck(4))));
}

#[test]
fn freeing_turns_every_stream_off_then_frees_every_table_or_keeps_both() {
    let (a, b, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    let mut s = set(&a, &b);
    let d = s.allocate().unwrap();
    s.attach(d, 0x100, 1, &mut t).unwrap();
    s.attach(d, 0x100, 6, &mut t).unwrap();
    s.map(d, (0, 0x9_0000_0000, PAGE), RW, &mut t).unwrap();
    a.busy_reads.set(u32::MAX);
    assert_eq!(s.free(d, &mut t), Err(SetError::Dart(DartError::FlushStuck(1))));
    assert!(t.tables.values().all(|v| !v.is_empty()), "no table freed");
    assert!(s.space(d).is_some(), "the domain is kept");
    a.busy_reads.set(1);
    s.free(d, &mut t).unwrap();
    assert_eq!((a.get(tcr(1)), a.get(tcr(6))), (0, 0));
    assert!(t.tables.values().all(Vec::is_empty), "every table freed");
    assert_eq!(s.allocate(), Ok(d), "the slot is free again");
}

#[test]
fn a_stream_whose_attach_flush_stuck_is_off_at_once_and_its_tables_wait() {
    let (a, b, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    let mut s = set(&a, &b);
    let d = s.allocate().unwrap();
    s.attach(d, 0x100, 1, &mut t).unwrap();
    a.busy_reads.set(u32::MAX);
    assert_eq!(s.attach(d, 0x100, 4, &mut t), Err(SetError::Dart(DartError::FlushStuck(4))));
    assert!(a.writes().contains(&(tcr(4), TCR_TRANSLATE_ENABLE)), "it had been turned on");
    assert_eq!((a.get(tcr(4)), a.get(ttbr(4))), (0, 0), "and is off as the attach returns");
    s.detach(d, 0x100, 1).unwrap_err();
    assert!(s.free(d, &mut t).is_err(), "not flushed yet, so its tables stay");
    assert!(t.tables.values().all(|v| !v.is_empty()));
    a.busy_reads.set(1);
    s.free(d, &mut t).unwrap();
    assert!(t.tables.values().all(Vec::is_empty));
}

#[test]
fn a_reset_that_fails_on_the_first_attach_is_retried_and_its_root_still_freed() {
    let (a, b, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    let mut s = set(&a, &b);
    let d = s.allocate().unwrap();
    a.busy_reads.set(u32::MAX);
    assert_eq!(s.attach(d, 0x100, 2, &mut t), Err(SetError::Dart(DartError::FlushStuck(0))));
    assert!(s.space(d).is_some(), "bound, with a root and no DART");
    assert_eq!(a.get(tcr(2)), 0, "the stream was never turned on");
    a.busy_reads.set(1);
    s.attach(d, 0x100, 2, &mut t).unwrap();
    assert_eq!((resets(&a), a.get(tcr(2))), (2, TCR_TRANSLATE_ENABLE), "the reset ran again");
    let other = s.allocate().unwrap();
    b.busy_reads.set(u32::MAX);
    assert!(s.attach(other, 0x101, 1, &mut t).is_err(), "b's reset fails");
    let root = s.space(other).unwrap().root;
    s.free(other, &mut t).unwrap();
    assert!(t.tables[&root].is_empty(), "the root of a domain whose DART never reset is freed");
}

#[test]
fn a_4k_grant_is_refused_and_leaves_nothing_mapped() {
    let (a, b, mut t) = (Regs::new(P3, 8), Regs::new(P3, 8), model());
    let mut s = set(&a, &b);
    let d = s.allocate().unwrap();
    s.attach(d, 0x100, 1, &mut t).unwrap();
    let tables = t.tables.clone();
    for grant in [
        (0x1000, 0x9_0000_1000, 0x1000),
        (0, 0x9_0000_0000, 0x1000),
        (0x3000, 0x9_0000_3000, 0x5000),
    ] {
        assert_eq!(s.map(d, grant, RW, &mut t), Err(SetError::Unaligned), "{grant:x?}");
    }
    assert_eq!(t.tables, tables, "no table written or made");
    let space = s.space(d).unwrap();
    assert!((0..4).all(|p| space.translate(&mut t, p * PAGE).is_none()));
}
