// NONOS Operating System (AGPL-3.0-or-later)
//! What the DART of MTP stopped is read once, from that DART alone and only
//! once it is taken, and is told in place of all that may follow from it.

use std::collections::{BTreeSet, HashMap};

use crate::apple::mtp_range::FIRMWARE;
use crate::apple::mtp_state::{Off, Reached};
use crate::apple::mtp_state_words::{words, words_of, WORDS_MAX};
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
fn a_fault_is_told_first_and_never_of_a_keyboard_that_is_up() {
    let stops = [Off::OwnFirmware, Off::OtherStream, Off::NotGiven];
    let mut codes = BTreeSet::new();
    for stop in stops {
        let said = words(Reached::Started, Some(stop)).unwrap();
        assert!(said.len() <= WORDS_MAX && said.starts_with("built-in: "), "{said}");
        codes.insert(said);
        for (reached, off) in [
            (Reached::Started, None),
            (Reached::Started, Some(Off::Timeout)),
            (Reached::Running, None),
            (Reached::Enabled, Some(Off::Crashed)),
        ] {
            assert_eq!(words_of(reached, off, Some(stop)), Some(said));
            assert_eq!(words_of(reached, off, None), words(reached, off));
        }
        assert_eq!(words_of(Reached::Enabled, None, Some(stop)), None);
    }
    assert_eq!(codes.len(), stops.len());
}
