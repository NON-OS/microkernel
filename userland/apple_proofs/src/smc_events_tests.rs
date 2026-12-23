// NONOS Operating System (AGPL-3.0-or-later)
//! The SMC notifications Asahi Linux takes for a change of the battery or the
//! charger, written out in full, and words beside them that are not.

use crate::apple::smc_events::battery_changed;

#[test]
fn only_the_words_of_the_battery_and_charger_count() {
    for w in [0x7101_0100, 0x7101_01ff, 0x7106_1234, 0x7113_0000, 0x7102_0000] {
        assert!(battery_changed(w), "{w:#x}");
    }
    for w in
        [0, u32::MAX, 0x7101_0200, 0x7102_0001, 0x7102_0100, 0x7107_0000, 0x7201_0101, 0x7203_0100]
    {
        assert!(!battery_changed(w), "{w:#x}");
    }
}
