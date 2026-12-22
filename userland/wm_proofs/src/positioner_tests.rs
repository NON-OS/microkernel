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

//! What each adjustment a client allows does to a popup off a 1000 by 800
//! output (geometry/positioner): a flip is kept only when it fits, a slide
//! moves it in, a resize cuts it, a slide first leaves nothing to cut, and
//! with none allowed it is slid in whole. An edge of one axis is the
//! middle of the other. A popup that exactly touches an
//! edge is not off it; one that starts at the far edge is not cut to one
//! pixel.

use crate::geometry::positioner::{place, Positioner};
use crate::geometry::positioner::{FLIP_X, FLIP_Y, RESIZE_X, RESIZE_Y, SLIDE_X, SLIDE_Y};
use crate::geometry::Rect;

const OUTPUT: Rect = Rect { x: 0, y: 0, width: 1000, height: 800 };
/// xdg_positioner edges.
const TOP: u32 = 1;
const BOTTOM: u32 = 2;
const LEFT: u32 = 3;
const RIGHT: u32 = 4;

/// A 200 by 200 popup on a one pixel anchor at (`x`, `y`) of a window
/// filling the output, by `anchor` and `gravity` on both axes.
fn at(x: i32, y: i32, edge: (u32, u32), adjust: u32) -> (u32, u32, u32, u32) {
    let p = Positioner {
        anchor_x: x,
        anchor_y: y,
        anchor_w: 1,
        anchor_h: 1,
        width: 200,
        height: 200,
        anchor: edge.0,
        gravity: edge.1,
        adjust,
        offset_x: 0,
        offset_y: 0,
    };
    let r = place(&p, OUTPUT, OUTPUT).rect;
    (r.x, r.y, r.width, r.height)
}

#[test]
fn each_adjustment_across_the_right_edge() {
    let right = |adjust| at(900, 300, (RIGHT, RIGHT), adjust);
    assert_eq!(right(FLIP_X), (700, 200, 200, 200), "flipped to grow left");
    assert_eq!(right(SLIDE_X | RESIZE_X), (800, 200, 200, 200), "slid in: nothing to cut");
    assert_eq!(right(RESIZE_X), (901, 200, 99, 200), "cut at the edge");
    assert_eq!(right(0), (800, 200, 200, 200), "none allowed: slid in whole");
    assert_eq!(right(FLIP_Y | SLIDE_Y | RESIZE_Y), (800, 200, 200, 200), "the other axis' bits");
}

#[test]
fn each_adjustment_across_the_bottom_edge() {
    let down = |adjust| at(300, 700, (BOTTOM, BOTTOM), adjust);
    assert_eq!(down(FLIP_Y), (200, 500, 200, 200), "flipped to grow up");
    assert_eq!(down(SLIDE_Y | RESIZE_Y), (200, 600, 200, 200), "slid in: nothing to cut");
    assert_eq!(down(RESIZE_Y), (200, 701, 200, 99), "cut at the edge");
    assert_eq!(down(FLIP_X | SLIDE_X | RESIZE_X), (200, 600, 200, 200), "the other axis' bits");
}

#[test]
fn a_popup_that_touches_an_edge_is_not_off_it() {
    assert_eq!(at(799, 300, (RIGHT, RIGHT), FLIP_X), (800, 200, 200, 200), "its right on 1000");
    assert_eq!(at(200, 300, (LEFT, LEFT), FLIP_X), (0, 200, 200, 200), "its left on 0");
    assert_eq!(at(300, 599, (BOTTOM, BOTTOM), FLIP_Y), (200, 600, 200, 200), "its foot on 800");
    assert_eq!(at(300, 200, (TOP, TOP), FLIP_Y), (200, 0, 200, 200), "its top on 0");
}

#[test]
fn a_popup_starting_at_the_far_edge_is_slid_in_not_cut_to_a_pixel() {
    assert_eq!(at(999, 300, (RIGHT, RIGHT), RESIZE_X), (800, 200, 200, 200));
    assert_eq!(at(300, 799, (BOTTOM, BOTTOM), RESIZE_Y), (200, 600, 200, 200));
}
