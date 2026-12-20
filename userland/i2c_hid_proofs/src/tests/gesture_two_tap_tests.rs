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

//! A two-finger tap is a secondary click, once, when the fingers lift, and
//! nothing else two fingers do is: a scroll, a third finger, the click
//! button, a touch held too long, or a resting finger another one taps
//! beside. A one-finger tap stays a left click.

use super::frames::{finger, frame, two, LIFTED};
use crate::hid::TouchSample;
use crate::input::gesture::TouchActions;
use crate::input::TouchGesture;

/// Run `frames` and collect what each report asked for.
fn run(g: &mut TouchGesture, frames: &[TouchSample]) -> Vec<TouchActions> {
    frames.iter().map(|f| g.on_touch(f)).collect()
}

/// `s` with the click button held.
fn pressed(mut s: TouchSample) -> TouchSample {
    s.button = true;
    s
}

fn secondaries(acts: &[TouchActions]) -> usize {
    acts.iter().filter(|a| a.secondary).count()
}

#[test]
fn two_fingers_tapped_click_the_secondary_button_once_on_lift() {
    let mut g = TouchGesture::default();
    let acts = run(&mut g, &[two(300, 400), two(301, 401), two(301, 402), LIFTED]);
    assert_eq!(secondaries(&acts), 1);
    assert!(acts[3].secondary, "the click came before the fingers lifted");
    assert!(acts.iter().all(|a| !a.button_down && a.motion.is_none() && a.wheel == 0));
}

#[test]
fn a_two_finger_tap_after_one_finger_lands_first_still_clicks() {
    let mut g = TouchGesture::default();
    let acts = run(&mut g, &[finger(300, 400), two(300, 400), finger(300, 400), LIFTED]);
    assert_eq!(secondaries(&acts), 1);
    assert!(acts.iter().all(|a| !a.button_down), "the first finger also clicked");
}

#[test]
fn a_hybrid_pad_reporting_one_finger_a_report_taps_too() {
    let mut g = TouchGesture::default();
    let other = frame(600, 400, true, true, 0, false);
    let acts = run(&mut g, &[two(300, 400), other, two(300, 400), other, LIFTED]);
    assert_eq!(secondaries(&acts), 1);
}

#[test]
fn a_two_finger_scroll_is_no_click() {
    let mut g = TouchGesture::default();
    let acts = run(&mut g, &[two(300, 400), two(300, 450), LIFTED]);
    assert!(acts.iter().any(|a| a.wheel != 0));
    assert_eq!(secondaries(&acts), 0);
}

#[test]
fn three_fingers_are_no_secondary_click() {
    let mut g = TouchGesture::default();
    let three = frame(300, 400, true, true, 3, false);
    assert_eq!(secondaries(&run(&mut g, &[two(300, 400), three, LIFTED])), 0);
}

#[test]
fn two_fingers_held_past_the_tap_bound_are_no_click() {
    let mut g = TouchGesture::default();
    // Eighty reports in all, the lift among them, is the longest tap.
    let mut frames = vec![two(300, 400); 80];
    frames.push(LIFTED);
    assert_eq!(secondaries(&run(&mut g, &frames)), 0);
    let mut g = TouchGesture::default();
    let mut frames = vec![two(300, 400); 79];
    frames.push(LIFTED);
    assert_eq!(secondaries(&run(&mut g, &frames)), 1, "the bound itself is a tap");
}

#[test]
fn pressing_the_pad_with_two_fingers_is_its_click_not_a_secondary_one() {
    let mut g = TouchGesture::default();
    let press = pressed(two(300, 400));
    assert_eq!(secondaries(&run(&mut g, &[two(300, 400), press, press, LIFTED])), 0);
}

#[test]
fn a_resting_finger_another_taps_beside_is_no_click() {
    let mut g = TouchGesture::default();
    let mut frames = vec![finger(300, 400); 50];
    frames.extend([two(300, 400), LIFTED]);
    assert_eq!(secondaries(&run(&mut g, &frames)), 0, "rested past the tap bound");
    let mut g = TouchGesture::default();
    let moved: Vec<_> = (0..10).map(|i| finger(300 + i * 20, 400)).collect();
    let acts = run(&mut g, &[moved.as_slice(), &[two(500, 400), LIFTED]].concat());
    assert_eq!(secondaries(&acts), 0, "the first finger travelled before the second came");
}

#[test]
fn a_one_finger_tap_stays_a_left_click() {
    let mut g = TouchGesture::default();
    let acts = run(&mut g, &[finger(300, 400), LIFTED]);
    assert!(acts[1].button_down && acts[1].button_up);
    assert_eq!(secondaries(&acts), 0);
}
