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
//! A box standing on a diamond footprint, drawn one column at a time: each
//! column is a span of roof and a span of wall, and a wall pixel may be a
//! window the facade decides.

use super::frame::Frame;

/// Pixels between window columns on a wall, and the width of a window.
pub const WINDOW_PITCH: i32 = 4;

#[derive(Debug, Clone, Copy)]
pub struct Prism {
    /// The footprint middle on the ground, and its half width; the half
    /// height is half that.
    pub cx: i32,
    pub cy: i32,
    pub a: i32,
    /// Wall height in pixels.
    pub h: i32,
    pub top: u32,
    pub left: u32,
    pub right: u32,
}

/// What a wall shows at a window: `col` counts windows from the wall
/// near corner, `floor` from the roof down. None draws plain wall.
pub trait Facade {
    /// Pixels per floor; under 3 the walls are drawn without windows.
    fn floor_px(&self) -> i32;
    fn window(&self, right: bool, col: i32, floor: i32) -> Option<u32>;
}

pub struct Blank;

impl Facade for Blank {
    fn floor_px(&self) -> i32 {
        0
    }

    fn window(&self, _: bool, _: i32, _: i32) -> Option<u32> {
        None
    }
}

/// The screen row of the near edge of the roof above column offset `dx`.
pub fn eave(p: &Prism, dx: i32) -> i32 {
    p.cy - p.h + p.a / 2 - dx.abs() / 2
}

pub fn prism(f: &mut Frame, p: &Prism, facade: &impl Facade) {
    let fp = facade.floor_px();
    let b = p.a / 2;
    for dx in -p.a..p.a {
        let x = p.cx + dx;
        let half = dx.abs() / 2;
        let roof_top = p.cy - p.h - b + half;
        let wall_top = p.cy - p.h + b - half;
        let wall_end = p.cy + b - half;
        f.vspan(x, roof_top, wall_top, p.top);
        let right = dx >= 0;
        let wall = if right { p.right } else { p.left };
        f.vspan(x, wall_top, wall_end, wall);
        let fx = if right { dx } else { dx + p.a };
        if fp < 3 || fx % WINDOW_PITCH == 0 || fx % WINDOW_PITCH == WINDOW_PITCH - 1 {
            continue;
        }
        let col = fx / WINDOW_PITCH;
        for y in wall_top..wall_end {
            let r = y - wall_top;
            if r % fp == 0 || r % fp == fp - 1 {
                continue;
            }
            if let Some(c) = facade.window(right, col, r / fp) {
                f.put(x, y, c);
            }
        }
    }
}

/// A flat diamond on the ground: tile (or block) footprint.
pub fn diamond(f: &mut Frame, cx: i32, cy: i32, a: i32, c: u32) {
    let b = a / 2;
    for dy in -b..b {
        // Rows above the middle count up from -1, so both halves match.
        let from_middle = if dy < 0 { -dy - 1 } else { dy };
        let half = (b - from_middle) * 2;
        f.hspan(cy + dy, cx - half, cx + half, c);
    }
}
