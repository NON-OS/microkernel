// NONOS Operating System (AGPL-3.0-or-later)
//! Which interfaces are read: those whose descriptor gives keys, each with
//! keys of its own. The trackpad and the unknown are left out and counted,
//! and never disturb the keyboard.

use crate::interface::{Fed, Interface};
use crate::model::keyboard::*;
use crate::model::mac::{Mac, KEYBOARD_AT};

const TRACKPAD_AT: u8 = 3;

#[test]
fn the_trackpad_is_left_out_and_does_not_touch_a_held_key() {
    let mut mac = Mac::up();
    mac.describe(TRACKPAD_AT, TRACKPAD);
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"]);
    for step in 0..5 {
        mac.report(TRACKPAD_AT, &[1, step, step]);
    }
    mac.report(TRACKPAD_AT, &[]);
    assert_eq!(mac.turn().len(), 0);
    let counts = mac.driver.interfaces.counts;
    assert_eq!((counts.ignored, counts.unknown), (1, 6));
    assert_eq!((counts.gaps, counts.refused), (0, 0));
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-a"]);
}

#[test]
fn an_interface_never_described_is_counted_and_not_read() {
    let mut mac = Mac::up();
    mac.hold(0, &[A]);
    mac.report(9, &keys(0, &[B]));
    assert_eq!(mac.turn(), ["+a"]);
    assert_eq!(mac.driver.interfaces.counts.unknown, 1);
}

#[test]
fn a_report_id_the_descriptor_gives_no_keys_is_counted_and_not_read() {
    let mut mac = Mac::up();
    mac.hold(0, &[A]);
    mac.report(KEYBOARD_AT, &[0x7F, 1, 2, 3]);
    assert_eq!(mac.turn(), ["+a"]);
    assert_eq!(mac.driver.interfaces.counts.unknown, 1);
    assert_eq!(Interface::new(KEYBOARD).unwrap().feed(&[0x7F]), Fed::NotOurs);
}

#[test]
fn a_descriptor_that_cannot_be_read_binds_nothing() {
    let end = KEYBOARD.iter().position(|&b| b == 0xC0).expect("the end of the keys");
    for cut in 0..=end {
        assert!(Interface::new(&KEYBOARD[..cut]).is_none(), "cut at {cut}");
    }
    assert!(Interface::new(&KEYBOARD[..=end]).is_some());
    let mut mac = Mac::up();
    mac.describe(5, &KEYBOARD[..20]);
    mac.report(5, &keys(0, &[B]));
    assert_eq!(mac.turn().len(), 0);
    let counts = mac.driver.interfaces.counts;
    assert_eq!((counts.ignored, counts.unknown), (1, 1));
}

#[test]
fn two_keyboards_hold_their_keys_apart() {
    let mut mac = Mac::up();
    mac.describe(4, KEYBOARD);
    mac.hold(0, &[A]);
    mac.report(4, &keys(0, &[B]));
    mac.report(4, &keys(0, &[]));
    assert_eq!(mac.turn(), ["+a", "+b", "-b"]);
}

#[test]
fn a_new_descriptor_releases_the_keys_of_its_interface() {
    for next in [KEYBOARD, TRACKPAD] {
        let mut mac = Mac::up();
        mac.hold(0, &[A]);
        mac.describe(KEYBOARD_AT, next);
        assert_eq!(mac.turn(), ["+a", "-a"]);
    }
}
