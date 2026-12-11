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
//! A plain box on the tile of a landmark block, lit as every box is.

use super::facade::Blank;
use super::frame::Frame;
use super::iso::Camera;
use super::light::{face, LEFT, RIGHT, ROOF};
use super::prism::{prism, Prism};
use crate::world::layout::block_origin;

/// A box of colour `c` lit as every box is, standing on tile (tx, ty) of
/// `block`; returns the box, so a caller can set things on it.
pub fn block_box(
    f: &mut Frame,
    cam: &Camera,
    block: u32,
    (tx, ty): (i32, i32),
    a: i32,
    h: i32,
    c: u32,
) -> Prism {
    let (bx, by) = block_origin(block);
    let (cx, cy) = cam.centre(bx + tx, by + ty);
    let p = Prism { cx, cy, a, h, top: face(c, ROOF), left: face(c, LEFT), right: face(c, RIGHT) };
    prism(f, &p, &Blank);
    p
}
