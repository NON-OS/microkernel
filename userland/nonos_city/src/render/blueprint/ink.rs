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
//! The colours of the Blueprint look, from the art bible night and its four
//! neon roles (city_neon/docs/art-bible.md), and its one stroke: a line
//! with a soft glow either side.

use super::super::frame::Frame;
use super::State;

/// Ink: the ground, and the faint grid the blocks stand on.
pub const INK: u32 = 0xFF05_060C;
pub const GRID: u32 = 0xFF1C_2340;
pub const RULE: u32 = 0xFF2C_3558;
/// Wall and roof fills, dark enough that a line behind a building is hidden
/// and a line in front reads.
pub const WALL_L: u32 = 0xFF0A_0D1A;
pub const WALL_R: u32 = 0xFF0E_1226;
pub const ROOF: u32 = 0xFF12_1730;

pub const CYAN: u32 = 0xFF2C_F2FF;
pub const MAGENTA: u32 = 0xFFFF_2BD6;
pub const AMBER: u32 = 0xFFFF_B02E;
pub const RED: u32 = 0xFFFF_3048;
pub const MIST: u32 = 0xFF45_507A;

/// The colour the lines of a state take.
pub const fn edge(s: State) -> u32 {
    match s {
        State::Failing => RED,
        State::Working => MAGENTA,
        State::Passing => CYAN,
        State::Untested => MIST,
    }
}

/// A line from `a` to `b` in `c`, with a glow at `glow` of 256 on the
/// pixels either side across its slope; 0 draws it bare.
pub fn line(f: &mut Frame, a: (i32, i32), b: (i32, i32), c: u32, glow: u32) {
    let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
    let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
    let steep = -dy > dx;
    let (mut x, mut y, mut err) = (a.0, a.1, dx + dy);
    loop {
        f.put(x, y, c);
        if glow > 0 {
            let (gx, gy) = if steep { (1, 0) } else { (0, 1) };
            f.blend(x + gx, y + gy, c, glow);
            f.blend(x - gx, y - gy, c, glow);
        }
        if (x, y) == b {
            return;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}
