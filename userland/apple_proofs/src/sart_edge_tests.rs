// NONOS Operating System (AGPL-3.0-or-later)
//! An entry of the firmware that covers nothing is in nobody's way.

use crate::apple::sart::{Sart, SartError};
use crate::sart_model::Model;

#[test]
fn an_entry_of_no_length_overlaps_nothing() {
    let m = Model::new();
    // The address of the first slot, in pages, inside the range asked for.
    m.set(0x40, 0x101);
    let mut s = Sart::probe(&m, b"apple,t6000-sart").unwrap();
    assert_eq!(s.firmware(), 1);
    assert_eq!(s.allow(0x10_0000, 0x4000), Ok(()));
    s.remove(0x10_0000, 0x4000).unwrap();
    m.set(0x80, 1);
    assert_eq!(s.allow(0x10_0000, 0x4000), Err(SartError::Overlap(0)), "of one page now");
}
