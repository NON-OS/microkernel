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
//! The shape of a building: its floors from the lines of its file, the tiers it
//! steps back in, and the landmark of a district, its first file, raised taller
//! and crowned with a spire.

use super::building::{Spec, MOST};
use super::crown::Crown;

/// Floors for a file of `lines`: a square root, so a long file towers
/// without one dwarfing the city: 7 floors for 50 lines, 24 for 1000.
pub fn floors(lines: u64) -> i64 {
    let mut n = 0i64;
    while (n + 1) * (n + 1) * 2 <= lines as i64 {
        n += 1;
    }
    (2 + n).min(MOST)
}

/// The floors in each tier and how far each steps in: setbacks as the
/// the edits of the file mount, and the top tier of an overhang wider than the one under.
pub fn tiers(f: i64, steps: i64, crown: Crown) -> [(i64, i64); 3] {
    match (f, steps, crown) {
        (f, _, Crown::Overhang) if f >= 8 => [(f * 6 / 10, 1), (f - f * 6 / 10, -1), (0, 0)],
        (f, s, _) if f >= 14 && s >= 1 => [(f * 5 / 10, 0), (f * 3 / 10, 2), (f - f * 8 / 10, 4)],
        (f, _, _) if f >= 8 => [(f * 7 / 10, 0), (f - f * 7 / 10, 2), (0, 0)],
        (f, _, _) => [(f, 0), (0, 0), (0, 0)],
    }
}

/// The landmark of a district, its first file: taller, crowned with a spire.
pub fn landmark(mut s: Spec) -> Spec {
    let risen = s.state.risen == s.floors;
    s.floors = (s.floors * 8 / 5).min(MOST);
    s.crown = Crown::Spire;
    s.tiers = tiers(s.floors, s.steps.max(1), s.crown);
    if risen {
        s.state.risen = s.floors;
    }
    s
}
