// NONOS Operating System (AGPL-3.0-or-later)
//! Which button a press of the trackpad is, and that it comes up as the one
//! it went down as.

use crate::pad_hand::{lay, touch, up, PALM, THUMB, TIP};

const ONE: (u8, u8, i16, i16) = (1, TIP, 0, 0);
const TWO: [(u8, u8, i16, i16); 2] = [ONE, (2, TIP, 800, 0)];

/// The buttons posted over two reports of a press, as the click needs two.
fn press(fingers: &[(u8, u8, i16, i16)]) -> Vec<String> {
    let mut mac = up();
    let mut seen = touch(&mut mac, 1, fingers);
    seen.extend(touch(&mut mac, 1, fingers));
    seen
}

#[test]
fn two_fingers_press_the_right_button_and_any_other_number_the_left() {
    assert_eq!(press(&TWO), ["+button2"]);
    assert_eq!(press(&[ONE]), ["+button1"]);
    assert_eq!(press(&[]), ["+button1"]);
    assert_eq!(press(&[TWO[0], TWO[1], (3, TIP, 1600, 0)]), ["+button1"]);
}

#[test]
fn a_thumb_or_a_palm_at_rest_does_not_make_a_second_finger() {
    for rest in [THUMB, PALM] {
        assert_eq!(press(&[ONE, (2, rest, 800, -400)]), ["+button1"]);
        assert_eq!(press(&[TWO[0], TWO[1], (3, rest, 1600, -400)]), ["+button2"]);
    }
    assert_eq!(press(&[(1, PALM, 0, 0), (2, PALM, 800, 0)]), ["+button1"]);
}

#[test]
fn the_button_that_went_down_is_the_one_that_comes_up() {
    let mut mac = up();
    touch(&mut mac, 1, &TWO);
    assert_eq!(touch(&mut mac, 1, &TWO), ["+button2"]);
    assert_eq!(touch(&mut mac, 1, &[ONE]).len(), 0, "a finger lifts, the press goes on");
    touch(&mut mac, 0, &[ONE]);
    assert_eq!(touch(&mut mac, 0, &[ONE]), ["-button2"]);
    touch(&mut mac, 0, &[]);
    touch(&mut mac, 1, &[ONE]);
    assert_eq!(touch(&mut mac, 1, &[ONE]), ["+button1"]);
    touch(&mut mac, 0, &TWO);
    assert_eq!(touch(&mut mac, 0, &TWO), ["-button1"]);
}

#[test]
fn a_right_button_held_comes_up_when_reports_are_lost() {
    let mut mac = up();
    touch(&mut mac, 1, &TWO);
    touch(&mut mac, 1, &TWO);
    mac.lose_one();
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["-button2"]);
    assert_eq!((0..20).map(|_| mac.turn().len()).sum::<usize>(), 0);
}

#[test]
fn a_press_the_input_queue_had_no_room_for_is_counted() {
    let mut mac = up();
    touch(&mut mac, 1, &TWO);
    nonos_libc::refuse_posts(1);
    assert_eq!(touch(&mut mac, 1, &TWO).len(), 0);
    assert_eq!(mac.driver.interfaces.posts.post_failures, 1);
}

#[test]
fn a_right_release_the_queue_refused_is_posted_once_it_takes_it() {
    for refused in [1, 3] {
        let mut mac = up();
        touch(&mut mac, 1, &TWO);
        touch(&mut mac, 1, &TWO);
        nonos_libc::refuse_posts(refused);
        touch(&mut mac, 0, &TWO);
        let seen: Vec<_> = [touch(&mut mac, 0, &TWO), touch(&mut mac, 1, &[ONE])].concat();
        let late: Vec<_> = (0..20).flat_map(|_| mac.turn()).collect();
        assert_eq!([seen, late].concat(), ["-button2", "+button1"], "refused {refused} times");
    }
}

#[test]
fn a_release_owed_is_posted_before_a_right_press_of_the_same_turn() {
    let held = [(&TWO[..], "-button2"), (&[ONE], "-button1")];
    for (refused, (held, up_as)) in [1, 2].into_iter().flat_map(|n| held.map(|h| (n, h))) {
        let mut mac = up();
        touch(&mut mac, 1, held);
        touch(&mut mac, 1, held);
        nonos_libc::refuse_posts(refused);
        for button in [0, 0, 1, 1] {
            lay(&mut mac, button, if button == 0 { held } else { &TWO });
        }
        assert_eq!(mac.turn(), [up_as, "+button2"], "refused {refused} times");
        assert_eq!((0..20).map(|_| mac.turn().len()).sum::<usize>(), 0);
    }
}

#[test]
fn a_tap_of_one_finger_stays_a_left_click_after_a_right_press() {
    let mut mac = up();
    touch(&mut mac, 1, &TWO);
    touch(&mut mac, 1, &TWO);
    touch(&mut mac, 0, &TWO);
    touch(&mut mac, 0, &TWO);
    touch(&mut mac, 0, &[]);
    touch(&mut mac, 0, &[ONE]);
    assert_eq!(touch(&mut mac, 0, &[]), ["+button1", "-button1"]);
}
