// NONOS Operating System (AGPL-3.0-or-later)
//! One t8110 DART against a model of its registers: reset refuses a locked
//! DART and leaves every stream off, enabled and flushed, its errors
//! cleared and unmasked; attach writes the TTBR before the TCR, each TLB
//! command after a store barrier; detach turns the stream off; an unmapped
//! page comes back only once its streams are flushed; a stuck TLB is
//! reported, never waited on forever; and a fault is read once.

use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::regs::*;
use crate::dart::table::Space;
use crate::dart::unit::{Dart, DartError};
use crate::dart_table_tests::{geometry, Model};
use crate::dart_unit_model::{P3_36, P3_42};

pub use crate::dart_unit_model::{Op, Regs};

#[test]
fn reset_leaves_every_stream_off_enabled_and_flushed() {
    let regs = Regs::new(P3_36, 40);
    regs.set(tcr(3), 1);
    regs.set(ttbr(3), 0x55);
    regs.set(ERROR, 0x8010_0001);
    let dart = Dart::reset(&regs).unwrap();
    assert_eq!(dart.geometry.streams, 40);
    for sid in 0..40 {
        assert_eq!((regs.get(tcr(sid)), regs.get(ttbr(sid))), (0, 0), "stream {sid}");
    }
    assert_eq!((regs.get(enable_word(0)), regs.get(enable_word(1))), (u32::MAX, u32::MAX));
    assert_eq!((regs.get(ERROR), regs.get(ERROR_MASK)), (0, 0));
    assert_eq!(regs.writes().iter().filter(|w| w.0 == TLB_CMD).count(), 40);
}

#[test]
fn a_dart_firmware_locked_or_unreadable_is_refused() {
    let locked = Regs::new(P3_36, 4);
    locked.set(PROTECT, PROTECT_TTBR_TCR);
    assert_eq!(Dart::reset(&locked).err(), Some(DartError::Locked));
    assert!(locked.log.borrow().is_empty(), "nothing written to a locked DART");
    let odd = Regs::new((40 << 24) | (36 << 16), 4);
    assert!(matches!(Dart::reset(&odd).err(), Some(DartError::Geometry(_))));
}

#[test]
fn attach_orders_the_tables_then_the_ttbr_then_the_tcr_then_the_flush() {
    for (p3, ias, four) in [(P3_36, 36, 0), (P3_42, 42, TCR_FOUR_LEVEL)] {
        let regs = Regs::new(p3, 4);
        let mut dart = Dart::reset(&regs).unwrap();
        let mut m = Model { tables: HashMap::new(), left: 8 };
        let space = Space::new(geometry(ias), &mut m).unwrap();
        regs.log.borrow_mut().clear();
        dart.attach(2, &space).unwrap();
        let ttbr_value = TTBR_VALID | (((space.root >> 14) as u32) << 2);
        let want = [
            Op::Barrier,
            Op::Write(ttbr(2), ttbr_value),
            Op::Write(tcr(2), TCR_TRANSLATE_ENABLE | four),
            Op::Barrier,
            Op::Write(TLB_CMD, tlb_flush(2)),
        ];
        assert_eq!(*regs.log.borrow(), want);
        dart.detach(2).unwrap();
        assert_eq!((regs.get(tcr(2)), regs.get(ttbr(2))), (0, 0));
    }
}

#[test]
fn every_tlb_command_follows_a_store_barrier() {
    let regs = Regs::new(P3_36, 8);
    let dart = Dart::reset(&regs).unwrap();
    dart.flush(3).unwrap();
    let log = regs.log.borrow();
    for (i, op) in log.iter().enumerate() {
        if matches!(op, Op::Write(TLB_CMD, _)) {
            assert_eq!(log[i - 1], Op::Barrier, "the TLB command at {i}");
        }
    }
}

#[test]
fn a_stream_or_root_the_dart_cannot_take_is_refused_with_nothing_written() {
    let regs = Regs::new(P3_36, 4);
    let mut dart = Dart::reset(&regs).unwrap();
    let mut m = Model { tables: HashMap::new(), left: 8 };
    let space = Space::new(geometry(36), &mut m).unwrap();
    regs.log.borrow_mut().clear();
    assert_eq!(dart.attach(4, &space), Err(DartError::NoStream(4)));
    assert_eq!(dart.detach(4), Err(DartError::NoStream(4)));
    let other = Space { geometry: geometry(42), ..space };
    assert_eq!(dart.attach(0, &other), Err(DartError::Root));
    let high = Space { root: 1 << 44, ..space };
    assert_eq!(dart.attach(0, &high), Err(DartError::Root));
    let off = Space { root: space.root + PAGE / 2, ..space };
    assert_eq!(dart.attach(0, &off), Err(DartError::Root));
    assert!(regs.log.borrow().is_empty());
}
