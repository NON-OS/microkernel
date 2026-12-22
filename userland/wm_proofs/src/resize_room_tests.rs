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

//! A resize keeps a window's origin while the display leaves it room there
//! (geometry/resize.rs): room of exactly MIN_WINDOW_DIM is room, cut to it;
//! less, on either axis alone, moves the window back onto the display at the
//! size asked.

use crate::geometry::constrain::MIN_WINDOW_DIM;
use crate::geometry::resize::resized;
use crate::geometry::Rect;

const W: u32 = 1000;
const H: u32 = 800;

fn at(x: u32, y: u32) -> Rect {
    Rect { x, y, width: 300, height: 200 }
}

fn wh(r: Rect) -> (u32, u32, u32, u32) {
    (r.x, r.y, r.width, r.height)
}

#[test]
fn room_of_the_least_size_is_room() {
    let m = MIN_WINDOW_DIM;
    assert_eq!(wh(resized(at(W - m, 100), 500, 300, W, H)), (W - m, 100, m, 300));
    assert_eq!(wh(resized(at(100, H - m), 500, 300, W, H)), (100, H - m, 500, m));
}

#[test]
fn less_room_on_either_axis_moves_the_window_back() {
    let m = MIN_WINDOW_DIM;
    assert_eq!(wh(resized(at(W - m + 1, 100), 500, 300, W, H)), (W - 500, 100, 500, 300));
    assert_eq!(wh(resized(at(100, H - m + 1), 500, 300, W, H)), (100, H - 300, 500, 300));
}
