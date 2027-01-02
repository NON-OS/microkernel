// NONOS Operating System (AGPL-3.0-or-later)
//! What the DART of MTP does as it is handed over is read without a write,
//! and every stream that is on, or that MTP is given, is named once.

use std::collections::HashMap;

use crate::apple::mtp_streams::shown;
use crate::dart::left::{Left, KEPT};
use crate::dart::regs::*;
use crate::dart::set::{DartSet, Unit};
use crate::dart_left_tests::{left_live, A};
use crate::dart_table_tests::Model;
use crate::dart_unit_model::{Regs, P3_36};

fn named(left: &Left, own: u8) -> Vec<(u8, u32, bool)> {
    shown(left, own).map(|h| (h.stream, h.tcr, h.ttbr.is_some())).collect()
}

#[test]
fn a_look_writes_nothing_and_ends_once_the_dart_is_taken() {
    let r = left_live();
    let mut s = DartSet::new(vec![Unit::probe(A, &r).unwrap()]);
    let left = s.look(A).unwrap();
    assert!(r.log.borrow().is_empty());
    assert_eq!((left, left.streams), (Left::read(&&r, 80), 80));
    assert_eq!(s.look(A + 1), None, "no such DART");
    let d = s.allocate().unwrap();
    s.attach(d, A, 7, &mut Model { tables: HashMap::new(), left: 64 }).unwrap();
    assert_eq!(s.look(A), None, "its streams are of this side now");
}

#[test]
fn each_stream_that_is_on_is_named_and_the_one_of_mtp_also_off() {
    let left = Left::read(&&left_live(), 80);
    let on =
        [(0, 1, true), (1, 6, false), (2, 3, false), (3, 0, true), (4, 4, false), (65, 9, true)];
    assert_eq!(named(&left, 0), on, "once, as found");
    let mut with_own = vec![(7, 0, false)];
    with_own.extend(on);
    assert_eq!(named(&left, 7), with_own);
    assert_eq!(named(&left, 80), on, "a stream it does not have is not off");
    let clean = Left::read(&&Regs::new(P3_36, 8), 8);
    assert_eq!(named(&clean, 0), [(0, 0, false)]);
}

#[test]
fn a_stream_past_those_kept_is_not_said_to_be_off() {
    let r = Regs::new(P3_36, 80);
    (0..80).for_each(|sid| r.set(tcr(sid), 1));
    let left = Left::read(&&r, 80);
    assert_eq!(shown(&left, 79).count(), KEPT);
    assert!(shown(&left, 79).all(|h| h.stream != 79));
}

#[test]
fn a_refused_tree_is_said_before_any_dart_is_asked_for() {
    const POSTURE: &str = include_str!("../../../src/arch/report_dma_posture.rs");
    const FOUND: &str = include_str!("../../../src/arch/aarch64/apple/mtp/found.rs");
    let at = |text: &str, what: &str| text.find(what).unwrap_or_else(|| panic!("{what} is gone"));
    assert!(at(POSTURE, "mtp::say_refused();") < at(POSTURE, "match crate::arch"));
    assert!(at(POSTURE, "DMA is unrestricted") < at(POSTURE, "mtp::say_found();"));
    assert!(at(POSTURE, "mtp::say_found();") < at(POSTURE, "decide_no_iommu_posture("));
    let said = &FOUND[at(FOUND, "pub fn say_refused() {")..at(FOUND, "pub fn say_found() {")];
    assert!(said.contains("refused_at()") && !said.contains("backend"));
}
