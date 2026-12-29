// NONOS Operating System (AGPL-3.0-or-later)
//! What is not wrapped in a Mach-O: a stage it cannot hold, and any stage
//! for a chip older than the M4.

use crate::flow_stage::macho::{needed, wrap, WINDOW};

#[test]
fn a_stage_without_its_entry_or_past_the_window_is_not_wrapped() {
    assert!(wrap(&[0u8; 0x800]).is_none());
    assert!(wrap(&vec![0u8; WINDOW as usize + 1]).is_none());
}

#[test]
fn m4_class_and_later_chips_need_the_mach_o() {
    for (brand, needs) in [("Apple M5\n", true), ("Apple M4 Pro", true), ("Apple M10 Max", true)] {
        assert_eq!(needed(brand), needs, "{brand}");
    }
    for brand in ["Apple M1", "Apple M3 Max", "", "Intel(R) Core(TM) i7"] {
        assert!(!needed(brand), "{brand}");
    }
}
