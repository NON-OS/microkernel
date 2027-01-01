// NONOS Operating System (AGPL-3.0-or-later)
//! The Fn key and the keys it changes, and that each comes up as what it
//! went down as.

use crate::model::keyboard::{keys, A, KEYBOARD};
use crate::model::mac::{Mac, KEYBOARD_AT};

const FN: usize = 9;
const UP: u8 = 0x52;
const F1: u8 = 0x3A;
const ENTER: u8 = 0x28;

/// The keyboard reports `down` held, with Fn or without.
fn hold(mac: &mut Mac, function: bool, down: &[u8]) -> Vec<String> {
    let mut report = keys(0, down);
    report[FN] = u8::from(function);
    mac.report(KEYBOARD_AT, &report);
    mac.turn()
}

/// The code `key` goes down with; it is let go again.
fn code(function: bool, key: u8) -> String {
    let mut mac = Mac::up();
    let down = hold(&mut mac, function, &[key]);
    let up = hold(&mut mac, function, &[]);
    assert_eq!((down.len(), up.len()), (1, 1));
    assert_eq!(down[0][1..], up[0][1..]);
    down[0][1..].to_string()
}

#[test]
fn fn_makes_the_arrows_and_backspace_the_keys_that_are_missing() {
    let made = [UP, 0x51, 0x50, 0x4F, 0x2A].map(|key| code(true, key));
    let (page_up, page_down, home, end, delete) =
        ("0x1207", "0x1208", "0x1205", "0x1206", "0x120a");
    assert_eq!(made, [page_up, page_down, home, end, delete]);
    assert_eq!(code(true, ENTER), code(false, ENTER));
    assert_eq!(code(false, UP), "0x1201");
    assert_eq!(code(true, A), code(false, A));
}

#[test]
fn the_volume_keys_need_no_fn_and_the_f_keys_behind_them_do() {
    let (f10, f11, f12) = (0x43, 0x44, 0x45);
    assert_eq!([f10, f11, f12].map(|k| code(false, k)), ["0x1301", "0x1302", "0x1303"]);
    assert_eq!([f10, f11, f12].map(|k| code(true, k)), ["0x110a", "0x110b", "0x110c"]);
    assert_eq!([code(false, F1), code(true, F1)], ["0x1101", "0x1101"], "no action of its own");
}

#[test]
fn a_key_stays_what_it_went_down_as_while_fn_comes_and_goes() {
    let mut mac = Mac::up();
    assert_eq!(hold(&mut mac, true, &[UP]), ["+0x1207"]);
    assert_eq!(hold(&mut mac, false, &[UP]).len(), 0);
    assert_eq!(hold(&mut mac, false, &[A, UP]), ["+a"]);
    assert_eq!(hold(&mut mac, true, &[1; 6]).len(), 0, "too many keys at once");
    assert_eq!(hold(&mut mac, false, &[A, UP]).len(), 0);
    assert_eq!(hold(&mut mac, false, &[]), ["-a", "-0x1207"]);
    assert_eq!(hold(&mut mac, false, &[UP]), ["+0x1201"]);
    assert_eq!(hold(&mut mac, true, &[]), ["-0x1201"]);
    assert_eq!(hold(&mut mac, true, &[]).len(), 0, "Fn alone is no key");
}

#[test]
fn a_keyboard_with_no_fn_keeps_its_f_keys_and_one_cut_before_it_is_refused() {
    let mut mac = Mac::up();
    hold(&mut mac, false, &[A]);
    mac.report(KEYBOARD_AT, &keys(0, &[A, UP])[..FN]);
    assert_eq!(mac.turn(), ["-a"]);
    assert_eq!(mac.driver.interfaces.counts.refused, 1);
    let at = KEYBOARD.windows(3).position(|w| w == [0x06, 0x00, 0xFF]).expect("the Fn key");
    let mut plain = KEYBOARD.to_vec();
    plain[at + 4] = 0x04;
    mac.describe(5, &plain);
    mac.report(5, &keys(0, &[0x45]));
    assert_eq!(mac.turn(), ["+0x110c"]);
}
