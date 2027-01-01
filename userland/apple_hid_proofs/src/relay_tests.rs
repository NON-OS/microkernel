// NONOS Operating System (AGPL-3.0-or-later)
//! The relay over time: not up yet, closed with a key down, opened again,
//! and not readable.

use nonos_libc::{serve_as, take_lines};

use crate::model::keyboard::*;
use crate::model::mac::Mac;

#[test]
fn a_relay_not_up_yet_is_waited_for() {
    let mut mac = Mac::off();
    for _ in 0..3 {
        assert_eq!(mac.driver.turn(&mut crate::read::buffer()), 500);
    }
    mac.open();
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"]);
    assert_eq!(mac.driver.turn(&mut crate::read::buffer()), 4);
}

#[test]
fn a_relay_that_closes_mid_press_releases_the_key_and_ends_its_repeat() {
    let mut mac = Mac::up();
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"]);
    mac.close();
    assert_eq!(mac.turn(), ["-a"]);
    for _ in 0..10 {
        assert_eq!(mac.turn().len(), 0);
    }
}

#[test]
fn a_relay_opened_again_is_read_from_its_own_descriptors() {
    let mut mac = Mac::up();
    mac.close();
    mac.turn();
    mac.open();
    mac.hold(0, &[B]);
    assert_eq!(mac.turn(), ["+b"]);
    assert_eq!(mac.driver.interfaces.counts, Default::default());
}

#[test]
fn a_relay_opened_again_between_two_turns_releases_and_forgets() {
    let mut mac = Mac::up();
    mac.describe(4, KEYBOARD);
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"]);
    mac.close();
    mac.open();
    mac.report(4, &keys(0, &[B]));
    assert_eq!(mac.turn(), ["-a"], "interface 4 is not described by this MTP");
    assert_eq!(mac.driver.interfaces.counts.unknown, 1);
    mac.hold(0, &[B]);
    assert_eq!(mac.turn(), ["+b"]);
}

#[test]
fn a_read_that_fails_releases_every_key_and_is_said_once() {
    let mut mac = Mac::up();
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"]);
    take_lines();
    serve_as("driver.usb_hid0");
    assert_eq!(mac.turn(), ["-a"]);
    assert_eq!(take_lines(), ["driver.apple_hid: a read failed (-1)\n"], "at once");
    assert_eq!(mac.turn().len(), 0);
    assert_eq!(take_lines(), [""; 0], "and once");
    assert_eq!(mac.driver.turn(&mut crate::read::buffer()), 500);
    serve_as("driver.apple_hid0");
    mac.hold(0, &[B]);
    assert_eq!(mac.turn(), ["+b"], "its interfaces are kept");
}

#[test]
fn a_flood_of_records_is_taken_a_part_a_turn_in_order() {
    let mut mac = Mac::off();
    mac.open();
    for _ in 0..50 {
        mac.hold(0, &[A]);
        mac.hold(0, &[]);
    }
    // The descriptor, then 63 reports; the transport is up by the first.
    assert_eq!(mac.turn().len(), 63);
    assert_eq!(take_lines(), ["driver.apple_hid: the keyboard transport is up\n"]);
    assert_eq!(mac.turn().len(), 37);
    assert_eq!(mac.driver.interfaces.counts, Default::default());
}
