// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Reports of an Apple trackpad through the tracker and into the gesture
//! engine the I2C touchpad driver ships: the cursor, the wheel, the taps and
//! a palm.

use super::apple_pad_wire::{pad, palm, report, tip, Touch};
use crate::gesture::{TouchActions, TouchGesture};
use crate::hid::TouchSample;
use nonos_hid_decode::apple_pad::{Report, Sample, Tracker};

struct Hand(Tracker, TouchGesture);

impl Hand {
    fn new() -> Self {
        Self(Tracker::new(pad()), TouchGesture::default())
    }

    /// One report felt by the engine, its sample put under the type of the
    /// driver field for field.
    fn feel(&mut self, button: u8, touches: &[Touch]) -> TouchActions {
        let r = Report::parse(&report(button, touches)).expect("whole");
        let Sample { x, y, x_max, y_max, tip, contacts, contact_id, button, confidence } =
            self.0.step(&r);
        let s = TouchSample { x, y, x_max, y_max, tip, contacts, contact_id, button, confidence };
        self.1.on_touch(&s)
    }
}

#[test]
fn one_finger_toward_the_user_moves_the_cursor_down_and_a_palm_does_not_stop_it() {
    let mut h = Hand::new();
    h.feel(0, &[tip(1, 0, 0)]);
    /* 100 units of 4000: speed 20, gain 14/16, 17 pixels and a half. */
    assert_eq!(h.feel(0, &[tip(1, 0, -100)]).motion, Some((0, 17)));
    let a = h.feel(0, &[palm(2, -900, 0), tip(1, 100, -100)]);
    assert_eq!((a.motion.map(|m| m.0), a.wheel), (Some(17), 0));
}

#[test]
fn a_palm_alone_moves_nothing() {
    let mut h = Hand::new();
    for x in [0, 100, 200] {
        assert_eq!(h.feel(0, &[palm(1, x, 0)]), TouchActions::default());
    }
}

#[test]
fn two_fingers_scroll_though_the_pad_lists_them_in_turn() {
    let mut h = Hand::new();
    h.feel(0, &[tip(1, 0, 0), tip(2, 800, 700)]);
    /* A notch is 2000 / 32 = 62 units; toward the user is a negative wheel. */
    let a = h.feel(0, &[tip(2, 800, 640), tip(1, 0, -62)]);
    assert_eq!((a.wheel, a.motion), (-1, None));
    let a = h.feel(0, &[tip(1, 0, -124), tip(2, 800, 580)]);
    assert_eq!((a.wheel, a.motion), (-1, None));
}

#[test]
fn taps_and_the_click_come_out_as_from_any_pad() {
    let mut h = Hand::new();
    h.feel(0, &[tip(1, 0, 0)]);
    let a = h.feel(0, &[]);
    assert!(a.button_down && a.button_up);
    h.feel(0, &[tip(1, 0, 0), tip(2, 500, 0)]);
    assert!(h.feel(0, &[]).secondary);
    h.feel(1, &[tip(1, 0, 0)]);
    assert!(h.feel(1, &[tip(1, 0, 0)]).button_down);
}
