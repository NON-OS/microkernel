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

//! A window resized from its edges (wayland/fit/resize.rs): the rect the
//! guest is told, the edges a client may name, and when a resize is taken.

use crate::fit::{Resize, Sides};

mod held_edges;
mod rect;
mod taken;

/// A 400 by 300 window at (100, 80) with a frame 24 wide and 40 high.
const FRAME: (u32, u32) = (24, 40);

const BASE: (u32, u32, u32, u32) = (100, 80, 424, 340);

const SCREEN: (u32, u32) = (1920, 1080);

const TOP: u32 = 30;

fn held(sides: Sides) -> Resize {
    Resize { sides, press: (200, 150), base: BASE, limits: ((0, 0), (0, 0)) }
}

fn at(dx: i32, dy: i32) -> (i32, i32) {
    (200 + dx, 150 + dy)
}
