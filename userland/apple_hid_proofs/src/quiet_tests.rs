// NONOS Operating System (AGPL-3.0-or-later)
//! What the driver says: when the transport comes and goes, with counts, and
//! nothing about a key.

use nonos_libc::take_lines;

use crate::model::keyboard::*;
use crate::model::mac::{Mac, KEYBOARD_AT};

#[test]
fn typing_says_nothing_and_a_close_says_counts_alone() {
    let mut mac = Mac::up();
    assert_eq!(take_lines(), ["driver.apple_hid: the keyboard transport is up\n"]);
    for key in 0x04..0x30 {
        mac.hold(LEFT_SHIFT, &[key]);
        mac.hold(0, &[]);
    }
    mac.report(KEYBOARD_AT, &[KEYS_ID]);
    mac.report(9, &keys(0, &[A]));
    mac.describe(7, TRACKPAD);
    mac.lose_one();
    mac.hold(0, &[A]);
    mac.turn();
    mac.turn();
    assert_eq!(take_lines(), [""; 0], "typing, a gap and a refusal are silent");
    mac.close();
    mac.turn();
    let said = "driver.apple_hid: the transport went down; 1 gaps, 1 refused, \
                1 interfaces and 1 reports not read, 0 posts refused\n";
    assert_eq!(take_lines(), [said]);
    mac.turn();
    assert_eq!(take_lines(), [""; 0], "said once");
}
