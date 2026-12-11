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
//! The street laid out: the square of the town hall at its west end, then every
//! district in the order it opened, its files as towers side by side in the
//! order they were first written, a lamp between one district and the
//! next. The size of a file picks a shorter or taller tower. x is in the
//! the pixels of street from its west end.

use alloc::vec::Vec;
use nonos_city::render::building::{floors, scramble};
use nonos_city::City;

/// The width of the square of the hall, the gap between towers, and the gap
/// between districts.
pub const SQUARE: i64 = 320;
pub const GAP: i64 = 4;
pub const BETWEEN: i64 = 56;

/// A tower in the street: where its west wall stands, its art, its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub x: i64,
    pub kind: usize,
    pub building: usize,
}

#[derive(Default)]
pub struct Street {
    pub towers: Vec<Placed>,
    /// Each building door, the middle of its tower, by building id.
    pub doors: Vec<i64>,
    /// Where the lamps stand, and where each district begins, by district.
    pub lamps: Vec<i64>,
    pub districts: Vec<i64>,
    pub len: i64,
}

/// Lays `city` out with towers of these `widths`; `by_height` names the
/// kinds from shortest to tallest.
pub fn lay(city: &City, widths: &[i64], by_height: &[usize]) -> Street {
    let mut s = Street {
        towers: Vec::new(),
        doors: alloc::vec![0; city.buildings.len()],
        lamps: Vec::new(),
        districts: Vec::new(),
        len: 0,
    };
    let mut x = SQUARE;
    for d in 0..city.districts.len() {
        s.lamps.push(x + BETWEEN / 2);
        x += BETWEEN;
        s.districts.push(x);
        for (id, b) in city.buildings.iter().enumerate().filter(|(_, b)| b.district == d) {
            let kind = pick(by_height, floors(b.lines), id);
            let w = widths.get(kind).copied().unwrap_or(64);
            s.towers.push(Placed { x, kind, building: id });
            s.doors[id] = x + w / 2;
            x += w + GAP;
        }
    }
    s.lamps.push(x + BETWEEN / 2);
    s.len = x + BETWEEN;
    s
}

/// A tower for a file of `floors` floors: its size picks the shorter,
/// middle or taller third of the kinds, and the file which one of those,
/// so a street of like files is not one tower over and over.
fn pick(by_height: &[usize], floors: i32, id: usize) -> usize {
    let n = by_height.len();
    if n == 0 {
        return 0;
    }
    let band = match floors {
        ..=4 => 0,
        5..=12 => 1,
        _ => 2,
    };
    let (from, to) = (band * n / 3, ((band + 1) * n / 3).max(band * n / 3 + 1));
    let k = scramble(id as u32, 11, 5) as usize % (to - from);
    by_height[(from + k).min(n - 1)]
}

impl Street {
    /// Where an agent stands at `building`, or for none, its place in the
    /// line waiting on the square of the hall.
    pub fn spot(&self, building: Option<usize>, id: u16) -> i64 {
        match building.and_then(|b| self.doors.get(b)) {
            Some(&x) => x + (id as i64 % 3 - 1) * 10,
            None => 120 + (id as i64 % 12) * 14,
        }
    }
}
