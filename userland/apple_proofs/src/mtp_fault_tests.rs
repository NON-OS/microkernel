// NONOS Operating System (AGPL-3.0-or-later)
//! What the DART of MTP stopped is read once, from that DART alone and only
//! once it is taken, and told by its stream, its code and its address.

use std::collections::HashMap;

use crate::apple::mtp_range::FIRMWARE;
use crate::apple::mtp_state::Off;
use crate::apple::mtp_why::fault;
use crate::dart::regs::*;
use crate::dart::set::{DartSet, Unit};
use crate::dart::unit::Fault;
use crate::dart_table_tests::Model;
use crate::dart_unit_model::{Regs, P3_42};

const RECORDED: u32 = ERROR_FLAG | 2 << 20 | 0x42;

fn at(stream: u8, iova: u64) -> Fault {
    Fault { stream, code: 1, iova }
}

#[test]
fn only_a_dart_that_was_taken_is_asked_and_once() {
    let (mtp, other) = (Regs::new(P3_42, 8), Regs::new(P3_42, 8));
    for r in [&mtp, &other] {
        r.set(ERROR, RECORDED);
    }
    let units = vec![Unit::probe(7, &mtp).unwrap(), Unit::probe(8, &other).unwrap()];
    let mut set = DartSet::new(units);
    assert_eq!(set.fault(7), None, "what firmware left is not of this side");
    assert!(mtp.writes().is_empty());
    let mut tables = Model { tables: HashMap::new(), left: 64 };
    let domain = set.allocate().unwrap();
    set.attach(domain, 7, 0, &mut tables).unwrap();
    assert_eq!(set.fault(7), None, "the reset cleared it");
    mtp.set(ERROR, RECORDED);
    mtp.set(ERROR_ADDR_LO, 0x104_0000);
    assert_eq!(set.fault(8), None);
    assert_eq!(set.fault(9), None);
    assert_eq!(set.fault(7), Some(Fault { stream: 2, code: 0x42, iova: 0x104_0000 }));
    assert_eq!(set.fault(7), None);
    let all_ones = || mtp.writes().iter().filter(|w| **w == (error_word(0), u32::MAX)).count();
    assert_eq!((all_ones(), mtp.get(error_word(1))), (1, 0), "the word of its eight streams");
    assert!((0..=255).all(|w| error_word(w).offset() + 4 <= 0x1e0), "eight words");
    mtp.set(ERROR, u32::MAX);
    let before = mtp.writes().len();
    assert_eq!(set.fault(7), None, "all ones is no answer");
    assert_eq!(mtp.writes().len(), before);
}

#[test]
fn a_fault_is_told_by_its_stream_and_then_by_its_address() {
    assert_eq!(fault(at(0, 0x100_0000), 0), Off::OwnFirmware);
    assert_eq!(fault(at(0, 0x10C_3FFF), 0), Off::OwnFirmware);
    assert_eq!(fault(at(0, 0xFF_FFFF), 0), Off::NotGiven);
    assert_eq!(fault(at(0, 0x10C_4000), 0), Off::NotGiven);
    assert_eq!(fault(at(0, 0), 0), Off::NotGiven);
    for stream in [1, 2, 3] {
        assert_eq!(fault(at(stream, FIRMWARE.start), 0), Off::OtherStream);
    }
    assert_eq!(fault(at(1, FIRMWARE.start), 1), Off::OwnFirmware, "the stream of the tree");
}

#[test]
fn only_an_address_without_an_entry_is_told_as_not_given() {
    for code in [1, 2, 4, 8] {
        assert_eq!(fault(Fault { stream: 0, code, iova: 0 }, 0), Off::NotGiven);
        assert_eq!(fault(Fault { stream: 0, code, iova: 0x100_0000 }, 0), Off::OwnFirmware);
    }
    for (code, iova) in [(0x10, 0), (0x20, 0), (0, 0), (3, 0), (0x40, 0), (0x10, 0x100_0000)] {
        assert_eq!(fault(Fault { stream: 0, code, iova }, 0), Off::NotLet, "{code:#x}");
    }
    assert_eq!(fault(Fault { stream: 1, code: 0x10, iova: 0 }, 0), Off::OtherStream);
}
