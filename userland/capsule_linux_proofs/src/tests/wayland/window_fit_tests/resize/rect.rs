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

//! The rect the guest is told: the edges held follow the pointer, inside the
//! least size, the screen, the menubar and the least of the client and most.

use super::{at, held, FRAME, SCREEN, TOP};
use crate::fit::resize::MIN_CONTENT;
use crate::fit::{sized, Resize, Sides};

#[test]
fn the_edges_held_follow_the_pointer_and_the_others_stay() {
    let br = Sides { right: true, bottom: true, ..Sides::default() };
    assert_eq!(sized(&held(br), at(50, 30), FRAME, TOP, SCREEN), (100, 80, 450, 330));
    let left = Sides { left: true, ..Sides::default() };
    assert_eq!(sized(&held(left), at(-30, 99), FRAME, TOP, SCREEN), (70, 80, 430, 300));
    let top = Sides { top: true, ..Sides::default() };
    assert_eq!(sized(&held(top), at(99, 20), FRAME, TOP, SCREEN), (100, 100, 400, 280));
}

#[test]
fn a_resize_keeps_the_least_size_the_screen_and_the_menubar() {
    let br = Sides { right: true, bottom: true, ..Sides::default() };
    let least = sized(&held(br), at(-5000, -5000), FRAME, TOP, SCREEN);
    assert_eq!(least, (100, 80, MIN_CONTENT.0, MIN_CONTENT.1));
    let most = sized(&held(br), at(9000, 9000), FRAME, TOP, SCREEN);
    assert_eq!(most, (100, 80, 1920 - 100 - 24, 1080 - 80 - 40), "to the screen's edge");
    let tl = Sides { left: true, top: true, ..Sides::default() };
    let up = sized(&held(tl), at(-5000, -5000), FRAME, TOP, SCREEN);
    assert_eq!(up, (0, TOP, 100 + 400, 80 + 300 - TOP), "the far edges stay");
    let down = sized(&held(tl), at(5000, 5000), FRAME, TOP, SCREEN);
    assert_eq!(down, (100 + 400 - MIN_CONTENT.0, 80 + 300 - MIN_CONTENT.1, 64, 48));
    let extreme = Resize {
        sides: br,
        press: (i32::MIN, i32::MIN),
        base: (u32::MAX, u32::MAX, 0, 0),
        limits: ((u32::MAX, u32::MAX), (1, 1)),
    };
    let _ = sized(&extreme, (i32::MAX, i32::MAX), (u32::MAX, u32::MAX), u32::MAX, (0, 0));
}

#[test]
fn a_window_off_the_screen_resized_from_its_low_edges_ends_at_the_screen() {
    let off = Resize {
        sides: Sides { left: true, top: true, ..Sides::default() },
        press: (1500, 700),
        base: (1500, 700, 1000, 800),
        limits: ((0, 0), (0, 0)),
    };
    let r = sized(&off, (0, 0), FRAME, TOP, SCREEN);
    assert_eq!(r, (0, TOP, 1920 - FRAME.0, 1080 - TOP - FRAME.1));
}

/// The least of the client and most size bound a resize: a left edge
/// dragged past the least stops there with the right edge kept, and a
/// corner dragged out stops at the most.
#[test]
fn a_resize_keeps_to_the_least_and_most_the_client_set() {
    let limits = ((300, 250), (500, 320));
    let left = Resize { limits, ..held(Sides { left: true, ..Sides::default() }) };
    let r = sized(&left, at(300, 0), FRAME, TOP, SCREEN);
    assert_eq!(r, (100 + 400 - 300, 80, 300, 300), "the right edge stays at the least");
    let br = Resize { limits, ..held(Sides { right: true, bottom: true, ..Sides::default() }) };
    assert_eq!(sized(&br, at(400, 400), FRAME, TOP, SCREEN), (100, 80, 500, 320));
    // A least over the most: the least.
    let odd = Resize { limits: ((600, 0), (500, 0)), ..br };
    assert_eq!(sized(&odd, at(0, 0), FRAME, TOP, SCREEN).2, 600);
}
