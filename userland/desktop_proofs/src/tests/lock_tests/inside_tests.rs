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

//! Whether a press on the lock screen lands in a box (state/lock/geometry.rs
//! inside): its left and top edges are in it, its right and bottom edges, a
//! box's width and height past its corner, are not, and a point left of or
//! above it is not, however far.

use crate::shell_lock::geometry::inside;

const BOX: (u32, u32, u32, u32) = (100, 50, 40, 20);

#[test]
fn a_box_holds_its_left_and_top_edges_and_not_its_right_and_bottom() {
    assert!(inside(BOX, 100, 50), "the corner");
    assert!(inside(BOX, 139, 69), "the last pixel");
    assert!(!inside(BOX, 140, 60), "the right edge is past it");
    assert!(!inside(BOX, 120, 70), "the bottom edge is past it");
}

#[test]
fn a_point_left_of_or_above_a_box_is_outside() {
    for (x, y) in [(99, 60), (120, 49), (0, 0), (0, 60), (120, 0), (99, 49)] {
        assert!(!inside(BOX, x, y), "({x}, {y})");
    }
    assert!(!inside((0, 0, 0, 0), 0, 0), "an empty box holds nothing");
}
