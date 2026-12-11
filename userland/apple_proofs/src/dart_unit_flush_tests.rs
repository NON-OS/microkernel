// NONOS Operating System (AGPL-3.0-or-later)
//! One t8110 DART flushes against the register model: an unmapped page
//! comes back only once its streams are flushed, a stuck TLB is reported,
//! and a fault is read once.

use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::regs::*;
use crate::dart::table::Space;
use crate::dart::unit::{Dart, DartError, Fault};
use crate::dart_table_tests::{geometry, Model};
use crate::dart_unit_model::{Regs, P3_36, RW};

fn flushes(regs: &Regs) -> Vec<u32> {
    regs.writes().iter().filter(|w| w.0 == TLB_CMD).map(|w| w.1).collect()
}

#[test]
fn an_unmapped_page_comes_back_only_after_every_stream_on_its_space_is_flushed() {
    let regs = Regs::new(P3_36, 8);
    let mut dart = Dart::reset(&regs).unwrap();
    let mut m = Model { tables: HashMap::new(), left: 8 };
    let space = Space::new(geometry(36), &mut m).unwrap();
    let other = Space::new(geometry(36), &mut m).unwrap();
    for sid in [0, 2, 5] {
        dart.attach(sid, &space).unwrap();
    }
    dart.attach(3, &other).unwrap();
    dart.detach(5).unwrap();
    space.map(&mut m, 4 * PAGE, 0x9_0000_0000, RW).unwrap();
    let stale = space.unmap(&mut m, 4 * PAGE).unwrap();
    // A flush that sticks keeps the page out of use and hands the token back.
    regs.busy_reads.set(u32::MAX);
    let (why, stale) = dart.retire(stale).unwrap_err();
    assert_eq!(why, DartError::FlushStuck(0));
    regs.busy_reads.set(1);
    regs.log.borrow_mut().clear();
    assert_eq!(dart.retire(stale), Ok(0x9_0000_0000));
    // Streams 0 and 2 hold the space; 5 was flushed by its detach; 3 is another.
    assert_eq!(flushes(&regs), [tlb_flush(0), tlb_flush(2)]);
}

#[test]
fn a_page_of_a_space_no_stream_uses_comes_back_with_no_flush() {
    let regs = Regs::new(P3_36, 4);
    let mut dart = Dart::reset(&regs).unwrap();
    let mut m = Model { tables: HashMap::new(), left: 8 };
    let space = Space::new(geometry(36), &mut m).unwrap();
    dart.attach(1, &space).unwrap();
    dart.detach(1).unwrap();
    space.map(&mut m, 0, 0x9_0000_4000, RW).unwrap();
    let stale = space.unmap(&mut m, 0).unwrap();
    regs.log.borrow_mut().clear();
    assert_eq!(dart.retire(stale), Ok(0x9_0000_4000));
    assert!(flushes(&regs).is_empty());
}

#[test]
fn a_stuck_tlb_is_reported_and_a_fault_is_read_once() {
    let regs = Regs::new(P3_36, 4);
    let dart = Dart::reset(&regs).unwrap();
    regs.busy_reads.set(u32::MAX);
    assert_eq!(dart.flush(1), Err(DartError::FlushStuck(1)));
    regs.set(ERROR, 0x8030_0042);
    regs.set(ERROR_ADDR_LO, 0x4000);
    regs.set(ERROR_ADDR_HI, 0x2);
    assert_eq!(dart.fault(), Some(Fault { stream: 3, code: 0x42, iova: 0x2_0000_4000 }));
    assert_eq!(dart.fault(), None);
}
