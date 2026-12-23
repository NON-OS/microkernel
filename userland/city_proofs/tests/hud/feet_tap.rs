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

//! A walking key tapped quicker than a frame (city/feet.rs): pressed and let
//! go between two ticks, it still takes the step of the tick after, west or
//! east, and a tap taken by that tick is not taken again.

use city_proofs::{replay, TERMINAL16};
use city_scene::street::lay;
use nonos_app_skeleton::{KEY_LEFT, KEY_RIGHT};

use super::city::feet::Feet;

#[test]
fn a_tap_between_two_ticks_takes_one_step() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let street = lay(&city, &[60; 7], &[0, 1, 2, 3, 4, 5, 6]);
    for (key, east) in [(KEY_RIGHT, true), ('a' as u32, false)] {
        let mut feet = Feet::new();
        feet.tick(&street, 0);
        let start = feet.owner.x;
        assert!(feet.key(key, true) && feet.key(key, false), "pressed and let go at 5 ms");
        feet.tick(&street, 16);
        let moved = feet.owner.x - start;
        assert!(if east { moved > 0 } else { moved < 0 }, "the tap stepped: moved {moved}");
        feet.tick(&street, 32);
        assert_eq!(feet.owner.x - start, moved, "and only once");
    }
}

#[test]
fn a_key_let_go_with_no_tap_since_the_last_tick_stands_still() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let street = lay(&city, &[60; 7], &[0, 1, 2, 3, 4, 5, 6]);
    let mut feet = Feet::new();
    feet.tick(&street, 0);
    feet.key(KEY_LEFT, true);
    feet.tick(&street, 16);
    feet.key(KEY_LEFT, false);
    feet.tick(&street, 32);
    let after = feet.owner.x;
    feet.tick(&street, 48);
    assert_eq!(feet.owner.x, after, "let go: no step after");
}
