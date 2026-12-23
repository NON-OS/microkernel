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
//! The names and agents set over the type of the ASCII look: each agent its
//! own `@` in the colour of what it is doing, and each name in letters on
//! a dark band one cell below where it goes, centred, so it reads over
//! any of the city. A name that would run off the edge of the picture is moved
//! in; one that falls outside it is not set.

use super::ascii::{Type, CELL};
use super::ascii_face::RAMP;
use super::ascii_letters::index;
use super::marks::{Agent, Mark};

/// The ink of a name, and the band behind it.
pub const NAME_INK: u32 = 0x00E6_F4FF;
pub const BAND: u32 = 0x0006_080E;

/// The cell under picture pixel `at`, if it is in a grid `cols` wide with
/// `cells` in all.
fn cell_of(at: (i64, i64), cols: usize, cells: usize) -> Option<(usize, usize)> {
    let (x, y) = (at.0.div_euclid(CELL.0 as i64), at.1.div_euclid(CELL.1 as i64));
    let rows = cells.div_ceil(cols.max(1));
    (x >= 0 && y >= 0 && (x as usize) < cols && (y as usize) < rows)
        .then_some((x as usize, y as usize))
}

pub fn over(types: &mut [Type], cols: usize, names: &[Mark], agents: &[Agent]) {
    let n = types.len();
    for a in agents {
        if let Some((x, y)) = cell_of(a.at, cols, n) {
            let t = &mut types[y * cols + x];
            *t = Type { face: RAMP[RAMP.len() - 1], ink: a.ink & 0x00FF_FFFF, ground: t.ground };
        }
    }
    for m in names {
        let Some((x, y)) = cell_of(m.at, cols, n) else { continue };
        let y = y + 1;
        let len = m.text.len() + 2;
        if y * cols >= n || len > cols {
            continue;
        }
        let x0 = x.saturating_sub(len / 2).min(cols - len);
        for (i, ch) in
            core::iter::once(b' ').chain(m.text.bytes()).chain(core::iter::once(b' ')).enumerate()
        {
            types[y * cols + x0 + i] = Type { face: index(ch), ink: NAME_INK, ground: BAND };
        }
    }
}
