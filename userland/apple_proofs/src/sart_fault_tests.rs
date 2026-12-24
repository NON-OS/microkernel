// NONOS Operating System (AGPL-3.0-or-later)
//! The SART with entries of the firmware and registers that do not take a
//! write: the entries of the firmware are never written, a full table is
//! said, a write that does not hold is found, and a changed entry is left.

use crate::apple::sart::{Sart, SartError, ENTRIES};
use crate::sart_model::Model;

const V3: &[u8] = b"apple,t6000-sart";
const PA: u64 = 0x8_1234_5000;

#[test]
fn the_entries_of_the_firmware_are_never_written_and_a_full_table_is_said() {
    let m = Model::new();
    // A flag, an address alone and a length alone: each is the firmware's.
    m.set(0, 1);
    m.set(0x40 + 4 * 5, 7);
    m.set(0x80 + 4 * 9, 1);
    let mut s = Sart::probe(&m, V3).unwrap();
    // One more set after the probe.
    m.set(4 * 2, 0xff);
    m.set(0x48, 0x9000);
    m.set(0x88, 1);
    let before = *m.regs.borrow();
    for i in 0..ENTRIES as u64 - 4 {
        s.allow(0x10_0000 * (i + 1), 0x1000).unwrap();
    }
    assert_eq!(s.allow(0x8000_0000, 0x1000), Err(SartError::Full));
    assert_eq!(s.firmware(), 0b10_0010_0101);
    for i in 0..ENTRIES as u64 - 4 {
        s.remove(0x10_0000 * (i + 1), 0x1000).unwrap();
    }
    assert_eq!(*m.regs.borrow(), before);
    assert!(m.writes.borrow().iter().all(|(o, _)| ![0, 2, 5, 9].contains(&(o / 4 % 16))));
    assert_eq!(s.remove(0x900_0000, 0x1000), Err(SartError::NotOurs));
}

#[test]
fn a_write_that_does_not_hold_is_found_and_a_changed_entry_left_alone() {
    let m = Model::new();
    let mut s = Sart::probe(&m, V3).unwrap();
    m.stuck.set(Some(0x40));
    assert_eq!(s.allow(PA, 0x1000), Err(SartError::NotWritten(0)));
    assert_eq!((*m.regs.borrow(), s.held()), ([0; 48], 0));
    m.stuck.set(None);
    s.allow(PA, 0x1000).unwrap();
    m.stuck.set(Some(0));
    assert_eq!(s.remove(PA, 0x1000), Err(SartError::Stuck(0)));
    assert_eq!(s.held(), 1, "still held to be live");
    m.stuck.set(None);
    let now = *m.regs.borrow();
    m.writes.borrow_mut().clear();
    assert_eq!(s.remove(PA, 0x1000), Err(SartError::Changed(0)));
    assert_eq!(s.allow(0x1000, 0x1000), Err(SartError::Changed(0)));
    assert_eq!((*m.regs.borrow(), m.writes.borrow().len()), (now, 0));
}
