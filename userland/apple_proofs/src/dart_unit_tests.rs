// NONOS Operating System (AGPL-3.0-or-later)
//! One t8110 DART against a model of its registers: reset refuses a locked
//! DART and leaves every stream off, enabled and flushed, its errors
//! cleared and unmasked; attach writes the TTBR before the TCR and flushes;
//! detach turns the stream off; a stuck TLB is reported, never waited on
//! forever; and a recorded fault is read with its address and cleared.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::regs::*;
use crate::dart::table::Space;
use crate::dart::unit::{Dart, DartError, DartRegs, Fault};
use crate::dart_table_tests::{geometry, Model};

pub struct Regs {
    pub r: RefCell<HashMap<u64, u32>>,
    pub log: RefCell<Vec<(u64, u32)>>,
    /// Reads of TLB_CMD that still say busy after each flush.
    pub busy_reads: Cell<u32>,
    left: Cell<u32>,
}

impl Regs {
    pub fn new(params3: u32, streams: u32) -> Self {
        let r = HashMap::from([(PARAMS3, params3), (PARAMS4, streams)]);
        let log = RefCell::default();
        Regs { r: RefCell::new(r), log, busy_reads: Cell::new(2), left: Cell::new(0) }
    }

    fn get(&self, o: u64) -> u32 {
        self.r.borrow().get(&o).copied().unwrap_or(0)
    }
}

impl DartRegs for &Regs {
    fn read32(&self, offset: u64) -> u32 {
        if offset == TLB_CMD {
            let left = self.left.get();
            self.left.set(left.saturating_sub(1));
            return if left > 0 { TLB_CMD_BUSY } else { 0 };
        }
        self.get(offset)
    }

    fn write32(&self, offset: u64, value: u32) {
        self.log.borrow_mut().push((offset, value));
        if offset == TLB_CMD {
            self.left.set(self.busy_reads.get());
        } else if offset == ERROR {
            let now = self.get(ERROR) & !value;
            self.r.borrow_mut().insert(ERROR, now);
        } else {
            self.r.borrow_mut().insert(offset, value);
        }
    }
}

const P3_36: u32 = (42 << 24) | (36 << 16);
const P3_42: u32 = (42 << 24) | (42 << 16);

#[test]
fn reset_leaves_every_stream_off_enabled_and_flushed() {
    let regs = Regs::new(P3_36, 40);
    regs.r.borrow_mut().extend([(tcr(3), 1), (ttbr(3), 0x55), (ERROR, 0x8010_0001)]);
    let dart = Dart::reset(&regs).unwrap();
    assert_eq!(dart.geometry.streams, 40);
    for sid in 0..40 {
        assert_eq!((regs.get(tcr(sid)), regs.get(ttbr(sid))), (0, 0), "stream {sid}");
    }
    assert_eq!((regs.get(enable_word(0)), regs.get(enable_word(1))), (u32::MAX, u32::MAX));
    assert_eq!((regs.get(ERROR), regs.get(ERROR_MASK)), (0, 0));
    let flushed = regs.log.borrow().iter().filter(|w| w.0 == TLB_CMD).count();
    assert_eq!(flushed, 40);
}

#[test]
fn a_dart_firmware_locked_or_unreadable_is_refused() {
    let locked = Regs::new(P3_36, 4);
    locked.r.borrow_mut().insert(PROTECT, PROTECT_TTBR_TCR);
    assert_eq!(Dart::reset(&locked).err(), Some(DartError::Locked));
    assert!(locked.log.borrow().is_empty(), "nothing written to a locked DART");
    let odd = Regs::new((40 << 24) | (36 << 16), 4);
    assert!(matches!(Dart::reset(&odd).err(), Some(DartError::Geometry(_))));
}

#[test]
fn attach_writes_the_ttbr_then_the_tcr_then_flushes() {
    for (p3, ias, four) in [(P3_36, 36, 0), (P3_42, 42, TCR_FOUR_LEVEL)] {
        let regs = Regs::new(p3, 4);
        let dart = Dart::reset(&regs).unwrap();
        let mut m = Model { tables: HashMap::new(), left: 8 };
        let space = Space::new(geometry(ias), &mut m).unwrap();
        regs.log.borrow_mut().clear();
        dart.attach(2, &space).unwrap();
        let ttbr_value = TTBR_VALID | (((space.root >> 14) as u32) << 2);
        let want =
            [(ttbr(2), ttbr_value), (tcr(2), TCR_TRANSLATE_ENABLE | four), (TLB_CMD, tlb_flush(2))];
        assert_eq!(*regs.log.borrow(), want);
        dart.detach(2).unwrap();
        assert_eq!((regs.get(tcr(2)), regs.get(ttbr(2))), (0, 0));
    }
}

#[test]
fn a_stream_or_root_the_dart_cannot_take_is_refused_with_nothing_written() {
    let regs = Regs::new(P3_36, 4);
    let dart = Dart::reset(&regs).unwrap();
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
    regs.r.borrow_mut().extend([
        (ERROR, 0x8030_0042),
        (ERROR_ADDR_LO, 0x4000),
        (ERROR_ADDR_HI, 0x2),
    ]);
    assert_eq!(dart.fault(), Some(Fault { stream: 3, code: 0x42, iova: 0x2_0000_4000 }));
    assert_eq!(dart.fault(), None);
}
