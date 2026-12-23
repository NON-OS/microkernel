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
//! A two-finger tap made while the clickpad button is held is no secondary
//! click: the press is the click, however the button bit reads in between.

use super::frames::{button, frame, LIFTED};
use crate::hid::TouchSample;
use crate::input::TouchGesture;

/// Two fingers at one place, the button bit as `b` says.
fn two_at(b: bool) -> TouchSample {
    frame(300, 400, true, true, 2, b)
}

#[test]
fn two_fingers_tapped_under_a_held_press_click_nothing() {
    let mut g = TouchGesture::default();
    g.on_touch(&button(true));
    assert!(g.on_touch(&button(true)).button_down, "the press is posted");
    // The one report of the tap reads the button up; the debounce still
    // holds it.
    g.on_touch(&two_at(false));
    // The lift reads it up too: the release of the press, and no tap.
    let lift = g.on_touch(&LIFTED);
    assert!(lift.button_up && !lift.secondary, "a secondary click with the release: {lift:?}");
}

#[test]
fn a_press_posted_during_a_two_finger_tap_ends_it() {
    let blind = |b| TouchSample { x_max: 0, y_max: 0, ..two_at(b) };
    let mut g = TouchGesture::default();
    g.on_touch(&two_at(false));
    g.on_touch(&blind(true));
    assert!(g.on_touch(&blind(true)).button_down, "the press is posted");
    g.on_touch(&blind(false));
    g.on_touch(&blind(false));
    let lift = g.on_touch(&LIFTED);
    assert!(!lift.secondary, "a secondary click after the press: {lift:?}");
}
