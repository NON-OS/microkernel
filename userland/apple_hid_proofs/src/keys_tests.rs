// NONOS Operating System (AGPL-3.0-or-later)
//! Typing: every key goes down once and comes up once, with the code it went
//! down with, under the modifiers of its report.

use nonos_libc::take_posted;

use crate::model::keyboard::*;
use crate::model::mac::{Mac, KEYBOARD_AT};

const NONE: Vec<String> = Vec::new();

#[test]
fn keys_go_down_and_up_in_the_order_reported() {
    let mut mac = Mac::up();
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"]);
    assert_eq!(mac.turn(), NONE, "nothing new, nothing posted");
    mac.hold(0, &[A, B]);
    mac.hold(0, &[B]);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["+b", "-a", "-b"]);
}

#[test]
fn a_modifier_shapes_the_key_and_marks_the_event() {
    let mut mac = Mac::up();
    mac.hold(LEFT_SHIFT, &[]);
    mac.hold(LEFT_SHIFT, &[A]);
    mac.hold(0, &[A]);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["+A", "-A"], "let go after Shift, with the code it went down with");
    mac.hold(LEFT_CTRL, &[B]);
    mac.driver.turn(&mut crate::read::buffer());
    let posted = take_posted();
    assert_eq!(posted.iter().map(|e| e.flags).collect::<Vec<_>>(), [1 << 1], "Ctrl");
}

#[test]
fn six_keys_are_held_at_once_and_a_seventh_disturbs_none() {
    let mut mac = Mac::up();
    let six = [4, 5, 6, 7, 8, 9];
    mac.hold(0, &six);
    assert_eq!(mac.turn(), ["+a", "+b", "+c", "+d", "+e", "+f"]);
    mac.hold(0, &[4, 5, 6, 7, 8, 9, 10]);
    assert_eq!(mac.turn(), NONE, "too many keys to name says nothing of those held");
    mac.hold(0, &[4, 5, 6, 7, 8, 10]);
    assert_eq!(mac.turn(), ["+g", "-f"]);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-a", "-b", "-c", "-d", "-e", "-g"]);
}

#[test]
fn a_held_key_repeats_until_it_is_let_go() {
    let mut mac = Mac::up();
    mac.hold(0, &[LEFT_ARROW]);
    let mut seen = Vec::new();
    for _ in 0..200 {
        seen.extend(mac.turn());
    }
    assert!(seen.len() > 2, "{seen:?}");
    assert!(seen.iter().all(|e| e == &seen[0] && e.starts_with('+')));
    mac.hold(0, &[]);
    assert_eq!(mac.turn().len(), 1);
    for _ in 0..200 {
        assert_eq!(mac.turn(), NONE);
    }
}

#[test]
fn a_media_key_and_a_letter_do_not_release_each_other() {
    let mut mac = Mac::up();
    mac.report(KEYBOARD_AT, &media(VOLUME_UP));
    let volume = mac.turn();
    assert_eq!(volume.len(), 1);
    mac.hold(0, &[A]);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["+a", "-a"]);
    mac.report(KEYBOARD_AT, &media(0));
    assert_eq!(mac.turn(), [volume[0].replace('+', "-")]);
}

#[test]
fn a_burst_longer_than_a_turn_is_all_taken_in_order() {
    let mut mac = Mac::up();
    for _ in 0..100 {
        mac.hold(0, &[A]);
        mac.hold(0, &[]);
    }
    let mut seen = Vec::new();
    for _ in 0..4 {
        seen.extend(mac.turn());
    }
    assert_eq!(seen, ["+a", "-a"].repeat(100));
}

#[test]
fn a_volume_key_held_repeats_until_it_comes_up() {
    let mut mac = Mac::up();
    mac.report(KEYBOARD_AT, &media(VOLUME_UP));
    let first = mac.turn();
    assert_eq!(first.len(), 1);
    let held: Vec<String> = (0..500).flat_map(|_| mac.turn()).collect();
    assert!(held.len() > 2 && held.iter().all(|e| *e == first[0]), "{held:?}");
    mac.report(KEYBOARD_AT, &media(0));
    assert_eq!(mac.turn(), [first[0].replace('+', "-")]);
    assert_eq!((0..500).map(|_| mac.turn().len()).sum::<usize>(), 0);
}
