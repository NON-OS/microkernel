// NONOS Operating System (AGPL-3.0-or-later)
//! The trackpad through the driver, from the records of the relay to the
//! events posted: it moves the pointer, clicks and scrolls once it gave its
//! surface, and whatever it sends, no key held is touched.

use nonos_hid_decode::apple_pad::Surface;
use nonos_libc::take_lines;

use crate::model::keyboard::{A, B, KEYBOARD, TRACKPAD};
use crate::model::mac::{Mac, KEYBOARD_AT};

// The reports of the pad as the proofs of its decoder lay them out.
#[path = "../../input_proofs/src/apple_pad_wire.rs"]
mod wire;
use wire::{pad, palm, range, report, tip, Touch};

const PAD_AT: u8 = 3;

/// A Mac whose trackpad gave its surface, that of the decoder proofs.
fn up() -> Mac {
    let mut mac = Mac::up();
    mac.describe(PAD_AT, TRACKPAD);
    let answer = range((-1000, -500), (3000, 1500));
    assert_eq!(Surface::parse(&answer), Some(pad()));
    mac.feature(PAD_AT, &answer);
    assert_eq!(mac.turn().len(), 0);
    mac
}

fn touch(mac: &mut Mac, button: u8, touches: &[Touch]) -> Vec<String> {
    mac.report(PAD_AT, &report(button, touches));
    mac.turn()
}

/// A report of a finger at rest that waits for the next turn.
pub fn finger(mac: &mut Mac, button: u8) {
    mac.report(PAD_AT, &report(button, &[tip(1, 0, 0)]));
}

/// One report of a finger at rest, the click held, and one of no finger.
pub fn press(mac: &mut Mac) -> Vec<String> {
    touch(mac, 1, &[tip(1, 0, 0)])
}

pub fn lift(mac: &mut Mac) -> Vec<String> {
    touch(mac, 0, &[])
}

/// Up, with the click held by one finger.
pub fn clicked() -> Mac {
    let mut mac = up();
    assert_eq!(touch(&mut mac, 1, &[tip(1, 0, 0)]).len(), 0);
    assert_eq!(touch(&mut mac, 1, &[tip(1, 0, 0)]), ["+button1"]);
    mac
}

#[test]
fn a_finger_moves_the_pointer_two_scroll_and_a_tap_clicks() {
    let mut mac = up();
    assert_eq!(touch(&mut mac, 0, &[tip(1, 0, 0)]).len(), 0);
    assert_eq!(touch(&mut mac, 0, &[tip(1, 100, 0)]), ["move 17,0"]);
    assert_eq!(touch(&mut mac, 0, &[tip(1, 100, -100)]), ["move 0,17"], "toward the user is down");
    touch(&mut mac, 0, &[tip(1, 400, -100)]);
    assert_eq!(touch(&mut mac, 0, &[]).len(), 0, "no tap after a drag");
    touch(&mut mac, 0, &[tip(1, 0, 0), tip(2, 800, 0)]);
    assert_eq!(touch(&mut mac, 0, &[tip(1, 0, -62), tip(2, 800, -62)]), ["wheel -1"]);
    touch(&mut mac, 0, &[]);
    touch(&mut mac, 0, &[tip(1, 0, 0)]);
    assert_eq!(touch(&mut mac, 0, &[]), ["+button1", "-button1"]);
}

#[test]
fn a_palm_moves_nothing() {
    let mut mac = up();
    for x in [0, 100, 200] {
        assert_eq!(touch(&mut mac, 0, &[palm(1, x, 0)]).len(), 0);
        let wide = Touch { size: 1200, ..tip(2, x, 500) };
        assert_eq!(touch(&mut mac, 0, &[palm(1, x, 0), wide]).len(), 0);
    }
}

#[test]
fn a_click_let_go_in_the_last_report_comes_up_soon() {
    let mut mac = clicked();
    assert_eq!(touch(&mut mac, 0, &[]).len(), 0);
    let silent: Vec<Vec<String>> = (0..20).map(|_| mac.turn()).collect();
    assert_eq!(silent.concat(), ["-button1"]);
    assert!(silent[..9].concat().is_empty(), "not before the pad is silent for 40 ms");
}

#[test]
fn a_click_held_still_stays_down() {
    let mut mac = clicked();
    assert_eq!((0..500).map(|_| mac.turn().len()).sum::<usize>(), 0);
    assert_eq!(touch(&mut mac, 1, &[tip(1, 100, 0)]), ["move 17,0"], "a drag");
}

#[test]
fn a_bad_report_of_the_pad_lets_its_click_go_and_touches_no_key() {
    let mut mac = clicked();
    mac.hold(0, &[A]);
    assert_eq!(mac.turn(), ["+a"]);
    let mut cut = report(1, &[tip(1, 0, 0)]);
    cut.pop();
    mac.report(PAD_AT, &cut);
    assert_eq!(mac.turn(), ["-button1"]);
    assert_eq!(mac.driver.interfaces.counts.refused, 1);
    assert_eq!((0..20).map(|_| mac.turn().len()).sum::<usize>(), 0, "nor does it go down again");
    mac.report(PAD_AT, &[0x44, 1, 2]);
    mac.report(PAD_AT, &[]);
    assert_eq!(mac.turn().len(), 0);
    assert_eq!(mac.driver.interfaces.counts.unknown, 2);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-a"]);
}

#[test]
fn a_gap_a_close_and_a_refused_read_let_the_click_go() {
    let mut mac = clicked();
    mac.lose_one();
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-button1"]);
    let mut mac = clicked();
    mac.close();
    assert_eq!(mac.turn(), ["-button1"]);
    mac.open();
    assert_eq!(touch(&mut mac, 0, &[tip(1, 0, 0)]).len(), 0);
    assert_eq!(mac.driver.interfaces.counts.unknown, 1, "not read before it gave its surface");
    let mut mac = clicked();
    nonos_libc::serve_as("driver.usb_hid0");
    assert_eq!(mac.turn(), ["-button1"]);
}

#[test]
fn the_pointer_does_not_jump_to_where_a_finger_is_after_a_gap() {
    let mut mac = up();
    touch(&mut mac, 0, &[tip(1, 0, 0)]);
    mac.lose_one();
    assert_eq!(touch(&mut mac, 0, &[tip(1, 300, 0)]).len(), 0);
    assert_eq!(touch(&mut mac, 0, &[tip(1, 400, 0)]), ["move 17,0"]);
}

#[test]
fn a_finger_from_before_a_gap_makes_no_tap_and_the_next_one_does() {
    for fingers in [&[tip(1, 0, 0)][..], &[tip(1, 0, 0), tip(2, 800, 0)]] {
        let mut mac = up();
        let tap = |mac: &mut Mac| {
            touch(mac, 0, fingers);
            touch(mac, 0, &[])
        };
        let clicked = tap(&mut mac);
        assert_eq!(clicked.len(), 2);
        touch(&mut mac, 0, fingers);
        mac.lose_one();
        assert_eq!(tap(&mut mac).len(), 0);
        assert_eq!(tap(&mut mac), clicked);
        mac.lose_one();
        assert_eq!(tap(&mut mac), clicked, "nothing was on the pad");
    }
}

#[test]
fn moves_the_input_queue_had_no_room_for_are_said_and_counted_for_good() {
    let mut mac = up();
    take_lines();
    let step = |mac: &mut Mac, n: i16| touch(mac, 0, &[tip(1, 10 * n, 0)]).len();
    step(&mut mac, 0);
    nonos_libc::refuse_posts(2);
    assert_eq!((1..3).map(|n| step(&mut mac, n)).sum::<usize>(), 0);
    let began = "driver.apple_hid: the system's input queue is full; touchpad input is being \
                 dropped\n";
    assert_eq!(take_lines(), [began], "said once a run");
    for n in 3..40 {
        step(&mut mac, n);
    }
    let ended = take_lines().concat();
    assert!(ended.contains("2 reports were dropped (2 since start)"), "{ended}");
    mac.close();
    mac.turn();
    assert!(take_lines().concat().contains("2 posts refused"));
    assert_eq!(mac.driver.interfaces.posts.post_failures, 2, "kept over a transport that went");
}

#[test]
fn a_surface_that_makes_no_sense_leaves_the_pad_off_and_the_keys_alone() {
    let mut mac = Mac::up();
    mac.hold(0, &[A]);
    mac.turn();
    take_lines();
    for bad in [&[0xd9u8, 1][..], &range((5, 0), (5, 9)), &[]] {
        mac.feature(PAD_AT, bad);
        assert_eq!(mac.turn().len(), 0);
        assert_eq!(take_lines(), ["driver.apple_hid: the trackpad is off, it gave no surface\n"]);
    }
    assert_eq!(touch(&mut mac, 0, &[tip(1, 0, 0)]).len(), 0);
    assert_eq!(mac.driver.interfaces.counts.unknown, 1);
    mac.feature(PAD_AT, &range((0, 0), (4000, 2000)));
    mac.turn();
    assert_eq!(take_lines(), ["driver.apple_hid: the trackpad is read\n"]);
    mac.hold(0, &[A, B]);
    assert_eq!(mac.turn(), ["+b"]);
}

#[test]
fn a_new_surface_lets_the_click_go_and_the_interface_of_the_pad_has_no_keys() {
    let mut mac = clicked();
    mac.hold(0, &[A]);
    mac.turn();
    mac.describe(4, KEYBOARD);
    mac.report(4, &crate::model::keyboard::keys(0, &[B]));
    assert_eq!(mac.turn(), ["+b"]);
    mac.feature(4, &range((0, 0), (4000, 2000)));
    assert_eq!(mac.turn(), ["-button1", "-b"]);
    mac.report(4, &report(0, &[tip(1, 0, 0)]));
    mac.report(4, &report(0, &[tip(1, 100, 0)]));
    assert_eq!(mac.turn(), ["move 17,0"]);
    mac.report(KEYBOARD_AT, &crate::model::keyboard::keys(0, &[]));
    assert_eq!(mac.turn(), ["-a"], "the keyboard is as it was");
}

#[test]
fn a_driver_started_again_reads_the_keyboard_and_the_trackpad() {
    let mut mac = clicked();
    mac.hold(0, &[A]);
    mac.driver_started_again();
    assert_eq!(mac.turn().len(), 0, "what waited for the one before it is gone");
    mac.hold(0, &[B]);
    assert_eq!(mac.turn(), ["+b"]);
    touch(&mut mac, 0, &[tip(1, 0, 0)]);
    assert_eq!(touch(&mut mac, 0, &[tip(1, 100, 0)]), ["move 17,0"]);
}
