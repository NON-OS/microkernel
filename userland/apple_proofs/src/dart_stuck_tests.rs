// NONOS Operating System (AGPL-3.0-or-later)
//! A page whose flush stuck stays with its holder: an unmap asked for a second
//! time says it is out only once every stream that could reach it was flushed.

use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::regs::*;
use crate::dart::set::{DartSet, SetError, Unit};
use crate::dart::table::MapError;
use crate::dart::unit::DartError;
use crate::dart_table_tests::Model;
use crate::dart_unit_model::{Regs, P3_36, RW};

const PA: u64 = 0x9_0000_0000;
const STUCK: Result<(), SetError> = Err(SetError::Dart(DartError::FlushStuck(1)));

/// A domain with stream 1 of one DART.
fn bound<'a>(r: &'a Regs, t: &mut Model) -> (DartSet<&'a Regs>, usize) {
    let mut s = DartSet::new(vec![Unit::probe(0x100, r).unwrap()]);
    let d = s.allocate().unwrap();
    s.attach(d, 0x100, 1, t).unwrap();
    (s, d)
}

#[test]
fn a_page_whose_flush_stuck_is_not_said_to_be_out_before_a_flush_is_done() {
    let (r, mut t) = (Regs::new(P3_36, 8), Model { tables: HashMap::new(), left: 64 });
    let (mut s, d) = bound(&r, &mut t);
    s.map(d, (0, PA, PAGE), RW, &mut t).unwrap();
    r.busy_reads.set(u32::MAX);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), STUCK);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), STUCK, "no flush was done since");
    r.busy_reads.set(1);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), Err(SetError::NotMapped), "now it is out");
    assert_eq!((r.get(tcr(1)), r.get(ttbr(1))), (0, 0), "and its stream is off");
}

#[test]
fn a_map_left_stranded_is_not_said_to_be_out_before_a_flush_is_done() {
    let (r, mut t) = (Regs::new(P3_36, 8), Model { tables: HashMap::new(), left: 64 });
    let (mut s, d) = bound(&r, &mut t);
    s.map(d, (PAGE, PA, PAGE), RW, &mut t).unwrap();
    assert_eq!(s.map(d, (0, PA, 2 * PAGE), RW, &mut t), Err(SetError::Map(MapError::Mapped)));
    r.busy_reads.set(u32::MAX);
    assert_eq!(s.map(d, (0, PA, 2 * PAGE), RW, &mut t), Err(SetError::Stranded));
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), STUCK);
    r.busy_reads.set(1);
    assert_eq!(s.unmap(d, 0, PAGE, &mut t), Err(SetError::NotMapped));
}
