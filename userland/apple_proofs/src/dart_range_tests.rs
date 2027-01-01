// NONOS Operating System (AGPL-3.0-or-later)
//! What a range names and no more: every page of it reaches its own physical
//! page, with the access given; one that runs past the top, or past what the
//! tables reach, changes nothing; a stream the DART does not have costs no
//! table and no reset; and one DART leaves a domain without the other.

use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::regs::*;
use crate::dart::set::{DartSet, SetError, Unit};
use crate::dart::unit::{Dart, DartError};
use crate::dart_table_tests::Model;
use crate::dart_unit_model::{Regs, P3_36, P3_42, RW};

const PA: u64 = 0x9_0000_0000;
const A: u32 = 0x100;
const B: u32 = 0x101;

fn model() -> Model {
    Model { tables: HashMap::new(), left: 64 }
}

fn set(regs: &[Regs]) -> DartSet<&Regs> {
    DartSet::new((A..).zip(regs).map(|(p, r)| Unit::probe(p, r).unwrap()).collect())
}

#[test]
fn every_page_of_a_range_reaches_its_own_and_the_ones_around_it_nothing() {
    let (regs, mut t) = ([Regs::new(P3_36, 8)], model());
    let mut s = set(&regs);
    let d = s.allocate().unwrap();
    s.attach(d, A, 0, &mut t).unwrap();
    s.map(d, (4 * PAGE, PA, 3 * PAGE), RW, &mut t).unwrap();
    let space = s.space(d).unwrap();
    for off in [0, 1, PAGE - 1, PAGE, 2 * PAGE + 5, 3 * PAGE - 1] {
        assert_eq!(space.translate(&mut t, 4 * PAGE + off), Some((PA + off, RW)), "{off:#x}");
    }
    let end = space.geometry.iova_end();
    for outside in [4 * PAGE - 1, 7 * PAGE, end + 4 * PAGE, u64::MAX] {
        assert_eq!(space.translate(&mut t, outside), None, "{outside:#x}");
    }
    assert_eq!(space.unmap(&mut t, 4 * PAGE + 1), None, "off a page");
    assert_eq!(space.unmap(&mut t, end + 4 * PAGE), None, "past the tables");
    assert!(space.translate(&mut t, 4 * PAGE).is_some());
}

#[test]
fn a_range_past_the_top_of_either_address_is_refused_whole() {
    let (regs, mut t) = ([Regs::new(P3_36, 8)], model());
    let mut s = set(&regs);
    let d = s.allocate().unwrap();
    s.attach(d, A, 0, &mut t).unwrap();
    let (tables, last) = (t.tables.clone(), u64::MAX - PAGE + 1);
    for (iova, pa) in [(last, PA), (0, last)] {
        let r = s.map(d, (iova, pa, 2 * PAGE), RW, &mut t);
        assert_eq!(r, Err(SetError::Unaligned), "{iova:#x} to {pa:#x}");
    }
    assert_eq!(s.map(d, (0, PA, 0), RW, &mut t), Err(SetError::Unaligned), "no page");
    assert_eq!(s.unmap(d, last, 2 * PAGE, &mut t), Err(SetError::Unaligned));
    assert_eq!(s.unmap(d, 0, 0, &mut t), Ok(()));
    assert!(t.tables == tables, "nothing was written");
}

#[test]
fn a_stream_the_dart_does_not_have_costs_no_table_and_no_reset() {
    let (regs, mut t) = ([Regs::new(P3_36, 8)], model());
    let mut s = set(&regs);
    let d = s.allocate().unwrap();
    for sid in [8, 9, 255] {
        assert_eq!(s.attach(d, A, sid, &mut t), Err(SetError::Dart(DartError::NoStream(sid))));
        assert!(s.space(d).is_none() && t.tables.is_empty() && regs[0].log.borrow().is_empty());
    }
    s.attach(d, A, 7, &mut t).unwrap();
    // The DART holds to it on its own too.
    let mut dart = Dart::reset(&regs[0]).unwrap();
    regs[0].log.borrow_mut().clear();
    assert_eq!(dart.attach(8, &s.space(d).unwrap()), Err(DartError::NoStream(8)));
    assert!(regs[0].log.borrow().is_empty());
}

#[test]
fn one_dart_leaves_a_domain_and_the_other_stays_in_it() {
    let (regs, mut t) = ([Regs::new(P3_36, 8), Regs::new(P3_36, 8)], model());
    for (gone, stays, left) in [(A, 1, B), (B, 0, A)] {
        let mut s = set(&regs);
        let d = s.allocate().unwrap();
        s.attach(d, A, 3, &mut t).unwrap();
        s.attach(d, B, 3, &mut t).unwrap();
        s.detach(d, gone, 3).unwrap();
        let other = s.allocate().unwrap();
        assert_eq!(s.attach(other, left, 3, &mut t), Err(SetError::Held), "{left:#x}");
        s.attach(other, gone, 3, &mut t).unwrap();
        s.free(d, &mut t).unwrap();
        assert_eq!(regs[stays].get(tcr(3)), 0, "off before its tables go");
        assert_ne!(regs[1 - stays].get(tcr(3)), 0, "that of the other domain");
    }
}

#[test]
fn the_narrowest_dart_sets_the_width() {
    let regs = [Regs::new(P3_42, 8), Regs::new((36 << 24) | (36 << 16), 8)];
    let widths: Vec<_> = regs.iter().map(|r| set(std::slice::from_ref(r)).ias()).collect();
    assert_ne!(widths[0], widths[1]);
    assert_eq!(set(&regs).ias(), widths.into_iter().min().unwrap());
    assert_eq!(set(&[]).ias(), None);
}
