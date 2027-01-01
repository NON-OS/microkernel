// NONOS Operating System (AGPL-3.0-or-later)
//! A tap while keys are typed is a hand at rest and no click; a press, a
//! move and the keys themselves are as ever.

use crate::model::keyboard::{media, A, B, LEFT_CTRL, LEFT_SHIFT, VOLUME_UP};
use crate::model::mac::{Mac, KEYBOARD_AT};
use crate::pad_hand::{touch, up, TIP};

const ONE: (u8, u8, i16, i16) = (1, TIP, 0, 0);
const TWO: [(u8, u8, i16, i16); 2] = [ONE, (2, TIP, 800, 0)];
const LEFT: [&str; 2] = ["+button1", "-button1"];
const RIGHT_ALT: u8 = 0x40;
const COMMAND: u8 = 0x08;
/// Turns, 4 ms each, until a key is no longer fresh.
const FRESH: usize = 75;

fn key(mac: &mut Mac, mods: u8, usage: u8) {
    mac.hold(mods, &[usage]);
    mac.hold(0, &[]);
    assert_eq!(mac.turn().len(), 2);
}

fn tap(mac: &mut Mac) -> Vec<String> {
    let mut seen = touch(mac, 0, &[ONE]);
    seen.extend(touch(mac, 0, &[]));
    seen
}

#[test]
fn a_tap_right_after_a_key_is_no_click_and_one_later_is() {
    let mut mac = up();
    assert_eq!(tap(&mut mac), LEFT, "nothing typed yet");
    for mods in [0, LEFT_SHIFT, RIGHT_ALT] {
        key(&mut mac, mods, A);
        assert_eq!(tap(&mut mac).len(), 0);
        touch(&mut mac, 0, &TWO);
        assert_eq!(touch(&mut mac, 0, &[]).len(), 0, "nor two fingers the right one");
        (0..FRESH).for_each(|_| assert_eq!(mac.turn().len(), 0));
        assert_eq!(tap(&mut mac), LEFT);
    }
}

#[test]
fn a_tap_a_key_falls_into_is_no_click() {
    let mut mac = up();
    touch(&mut mac, 0, &[ONE]);
    key(&mut mac, 0, A);
    assert_eq!(touch(&mut mac, 0, &[]).len(), 0, "the key after it landed");
    key(&mut mac, 0, B);
    touch(&mut mac, 0, &[ONE]);
    for _ in 0..FRESH {
        mac.turn();
    }
    assert_eq!(touch(&mut mac, 0, &[]).len(), 0, "the key before it landed");
    assert_eq!(tap(&mut mac), LEFT, "the next touch is its own");
}

#[test]
fn a_shortcut_a_held_key_and_a_modifier_alone_are_not_typing() {
    let mut mac = up();
    for mods in [LEFT_CTRL, COMMAND] {
        key(&mut mac, mods, A);
        assert_eq!(tap(&mut mac), LEFT);
    }
    mac.hold(LEFT_SHIFT, &[]);
    mac.turn();
    assert_eq!(tap(&mut mac), LEFT);
    mac.hold(0, &[A]);
    mac.turn();
    for _ in 0..FRESH {
        mac.turn();
    }
    mac.hold(LEFT_SHIFT, &[A]);
    mac.turn();
    let seen = tap(&mut mac);
    assert!(LEFT.iter().all(|b| seen.iter().any(|s| s == b)), "no key went down: {seen:?}");
}

#[test]
fn keys_still_held_after_too_many_were_are_not_typed_again() {
    let mut mac = up();
    mac.hold(0, &[4, 5, 6, 7, 8, 9]);
    mac.turn();
    mac.hold(0, &[4, 5, 6, 7, 8, 9, 10]);
    (0..FRESH).for_each(|_| drop(mac.turn()));
    mac.hold(0, &[4, 5, 6, 7, 8, 9]);
    mac.hold(0, &[]);
    mac.turn();
    assert_eq!(tap(&mut mac), LEFT);
}

#[test]
fn a_media_key_is_not_typing_though_a_letter_came_before_it() {
    let mut mac = up();
    mac.hold(0, &[A]);
    (0..=FRESH).for_each(|_| drop(mac.turn()));
    mac.report(KEYBOARD_AT, &media(VOLUME_UP));
    mac.turn();
    let seen = tap(&mut mac);
    assert!(LEFT.iter().all(|b| seen.iter().any(|s| s == b)), "{seen:?}");
}

#[test]
fn a_press_and_a_move_go_on_while_keys_are_typed() {
    let mut mac = up();
    key(&mut mac, 0, A);
    touch(&mut mac, 0, &[ONE]);
    assert_eq!(touch(&mut mac, 0, &[(1, TIP, 100, 0)]), ["move 17,0"]);
    touch(&mut mac, 1, &[(1, TIP, 100, 0)]);
    assert_eq!(touch(&mut mac, 1, &[(1, TIP, 100, 0)]), ["+button1"]);
    key(&mut mac, 0, B);
    touch(&mut mac, 0, &[(1, TIP, 100, 0)]);
    assert_eq!(touch(&mut mac, 0, &[(1, TIP, 100, 0)]), ["-button1"]);
}
