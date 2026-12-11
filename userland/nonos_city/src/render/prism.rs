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
//! column is a span of roof and a span of wall. The far edge of the roof takes a
//! rim of light, the near corner an edge of it, the wall foot the dark of
//! the ground it meets, and a wall pixel may be a window the facade decides.

use super::facade::{Facade, WINDOW_PITCH};
use super::frame::{mix, Frame};
use super::light::add;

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

/// The screen row of the near edge of the roof above column offset `dx`.
pub fn eave(p: &Prism, dx: i32) -> i32 {
    p.cy - p.h + p.a / 2 - dx.abs() / 2
}

pub fn prism(f: &mut Frame, p: &Prism, facade: &impl Facade) {
    let fp = facade.floor_px();
    let b = p.a / 2;
    let ao = (p.a / 2).clamp(1, 10).min(p.h.max(1));
    let rim = add(p.top, 0xFFFF_FFFF, 40);
    for dx in -p.a..p.a {
        let x = p.cx + dx;
        let half = dx.abs() / 2;
        let roof_top = p.cy - p.h - b + half;
        let wall_top = p.cy - p.h + b - half;
        let wall_end = p.cy + b - half;
        f.vspan(x, roof_top, wall_top, p.top);
        f.put(x, roof_top, rim);
        let right = dx >= 0;
        let mut wall = if right { p.right } else { p.left };
        if dx == -1 {
            wall = mix(wall, p.top, 90);
        }
        f.vspan(x, wall_top, wall_end - ao, wall);
        for k in 0..ao {
            f.put(x, wall_end - ao + k, mix(wall, 0xFF05_0710, (k + 1) as u32 * 110 / ao as u32));
        }
        let fx = if right { dx } else { dx + p.a };
        if fp < 3 || fx % WINDOW_PITCH == 0 || fx % WINDOW_PITCH == WINDOW_PITCH - 1 {
            continue;
        }
        super::facade::windows(
            f,
            facade,
            (x, right, fx / WINDOW_PITCH),
            wall_top,
            wall_end - ao / 2,
            fp,
        );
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
