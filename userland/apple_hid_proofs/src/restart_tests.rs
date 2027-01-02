// NONOS Operating System (AGPL-3.0-or-later)
//! A key held while the driver dies and another is started. The new one holds
//! nothing: it says no key until the keyboard reports, releases none it did
//! not press, and no key it pressed stays down.

use crate::model::keyboard::{A, B, LEFT_SHIFT};
use crate::model::mac::Mac;

/// Usage 39h of the keyboard page.
const CAPS_LOCK: u8 = 0x39;

/// A Mac whose driver died with `a` held, and another in its place.
fn again(mods: u8) -> Mac {
    let mut mac = Mac::up();
    mac.hold(mods, &[A]);
    assert_eq!(mac.turn(), [if mods == 0 { "+a" } else { "+A" }]);
    mac.driver_started_again();
    assert_eq!(mac.turn().len(), 0, "nothing pressed, nothing repeated");
    mac
}

#[test]
fn a_key_let_go_after_the_restart_is_no_release_of_the_new_driver() {
    let mut mac = again(0);
    mac.hold(0, &[]);
    assert_eq!(mac.turn().len(), 0);
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"], "pressed again it is a press");
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-a"]);
}

#[test]
fn a_key_still_held_is_pressed_once_more_with_the_next_and_comes_up_once() {
    let mut mac = again(0);
    mac.hold(0, &[A, B]);
    assert_eq!(mac.turn(), ["+a", "+b"]);
    mac.hold(0, &[B]);
    assert_eq!(mac.turn(), ["-a"]);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-b"]);
}

#[test]
fn a_held_shift_is_that_of_the_next_report() {
    let mut mac = again(LEFT_SHIFT);
    mac.hold(LEFT_SHIFT, &[B]);
    assert_eq!(mac.turn(), ["+B"]);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-B"]);
    mac.hold(0, &[B]);
    assert_eq!(mac.turn(), ["+b"], "no Shift stays");
}

#[test]
fn caps_lock_is_off_after_the_restart_whatever_it_was_and_turns_on_as_before() {
    let mut mac = Mac::up();
    let tap = |mac: &mut Mac, key: u8| {
        mac.hold(0, &[key]);
        mac.hold(0, &[]);
        mac.turn()
    };
    tap(&mut mac, CAPS_LOCK);
    assert_eq!(tap(&mut mac, A), ["+A", "-A"], "on before");
    mac.driver_started_again();
    assert_eq!(mac.turn().len(), 0);
    assert_eq!(tap(&mut mac, A), ["+a", "-a"], "off in the new driver");
    tap(&mut mac, CAPS_LOCK);
    assert_eq!(tap(&mut mac, A), ["+A", "-A"]);
}
