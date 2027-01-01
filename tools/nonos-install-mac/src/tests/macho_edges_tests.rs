// NONOS Operating System (AGPL-3.0-or-later)
//! What is not wrapped in a Mach-O: a stage it cannot hold, and any stage
//! for a chip older than the M4; and no stage at all for a chip not known.

use super::fixture::*;
use super::flow_tests::{record, NONOS, REC};
use super::verify_tests::{object, test_keys};
use crate::flow::Stop;
use crate::flow_stage::macho::{needed, wrap, WINDOW};
use crate::flow_stage::stage;
use crate::guard::MIN_FREE;
use crate::verify::sha256_hex;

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

/// Which form iBoot enters hangs on the chip, so a Mac that does not say
/// which it has is not staged: nothing is written, the record neither.
#[test]
fn a_mac_that_does_not_say_its_chip_is_never_staged() {
    let (k, o) = (test_keys(41), object());
    for chip in [
        (false, ""),
        (false, "Apple M1\n"),
        (true, "\n"),
        (true, "Apple processor\n"),
        (true, "Apple M\n"),
    ] {
        let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
        record(&mut mac, Some("disk3s7"), None);
        mac.chip = chip;
        let r = stage(&mut mac, &o, &sha256_hex(&o), &k.sign(&o), &k.keys(), "t", REC);
        assert_eq!(r, Err(Stop::Unreadable("the chip of this Mac")), "{chip:?}");
        assert!(mac.written.is_empty(), "{chip:?}");
        assert!(mac.logged.iter().any(|l| l.contains("sysctl")), "{chip:?}: {:?}", mac.logged);
    }
}
