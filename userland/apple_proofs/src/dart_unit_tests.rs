// NONOS Operating System (AGPL-3.0-or-later)
//! One t8110 DART against a model of its registers: reset refuses a locked
//! DART and leaves every stream off, enabled and flushed, its errors
//! cleared and unmasked; attach writes the TTBR before the TCR, each TLB
//! command after a store barrier; detach turns the stream off; an unmapped
//! page comes back only once its streams are flushed; a stuck TLB is
//! reported, never waited on forever; and a fault is read once.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::pte::Access;
use crate::dart::regs::*;
use crate::dart::table::Space;
use crate::dart::unit::{Dart, DartError, DartRegs, Fault};
use crate::dart_table_tests::{geometry, Model};

/// What the model logs: a register write, or a store barrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Write(Reg, u32),
    Barrier,
}

pub struct Regs {
    r: RefCell<HashMap<Reg, u32>>,
    pub log: RefCell<Vec<Op>>,
    /// Reads of TLB_CMD that still say busy after each flush.
    pub busy_reads: Cell<u32>,
    left: Cell<u32>,
}

impl Regs {
    pub fn new(params3: u32, streams: u32) -> Self {
        let r = RefCell::new(HashMap::from([(PARAMS3, params3), (PARAMS4, streams)]));
        Regs { r, log: RefCell::default(), busy_reads: Cell::new(2), left: Cell::new(0) }
    }

    pub fn get(&self, r: Reg) -> u32 {
        self.r.borrow().get(&r).copied().unwrap_or(0)
    }

    pub fn set(&self, r: Reg, v: u32) {
        self.r.borrow_mut().insert(r, v);
    }

    fn writes(&self) -> Vec<(Reg, u32)> {
        let log = self.log.borrow();
        log.iter()
            .filter_map(|o| if let Op::Write(r, v) = *o { Some((r, v)) } else { None })
            .collect()
    }
}

impl DartRegs for &Regs {
    fn read32(&self, r: Reg) -> u32 {
        if r == TLB_CMD {
            let left = self.left.get();
            self.left.set(left.saturating_sub(1));
            return if left > 0 { TLB_CMD_BUSY } else { 0 };
        }
        self.get(r)
    }

    fn write32(&self, r: Reg, value: u32) {
        self.log.borrow_mut().push(Op::Write(r, value));
        match r {
            TLB_CMD => self.left.set(self.busy_reads.get()),
            ERROR => self.set(ERROR, self.get(ERROR) & !value),
            _ => self.set(r, value),
        }
    }

    fn barrier(&self) {
        self.log.borrow_mut().push(Op::Barrier);
    }
}

const P3_36: u32 = (42 << 24) | (36 << 16);
const P3_42: u32 = (42 << 24) | (42 << 16);
const RW: Access = Access { read: true, write: true, cached: true };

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
fn a_stream_or_root_the_dart_cannot_take_is_refused_with_nothing_written() {
    let regs = Regs::new(P3_36, 4);
    let mut dart = Dart::reset(&regs).unwrap();
    let mut m = Model { tables: HashMap::new(), left: 8 };
    let space = Space::new(geometry(36), &mut m).unwrap();
    regs.log.borrow_mut().clear();
    assert_eq!(dart.attach(4, &space), Err(DartError::NoStream(4)));
    let other = Space { geometry: geometry(42), ..space };
    assert_eq!(dart.attach(0, &other), Err(DartError::Root));
    let high = Space { root: 1 << 44, ..space };
    assert_eq!(dart.attach(0, &high), Err(DartError::Root));
    let off = Space { root: space.root + PAGE / 2, ..space };
    assert_eq!(dart.attach(0, &off), Err(DartError::Root));
    assert!(regs.log.borrow().is_empty());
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
