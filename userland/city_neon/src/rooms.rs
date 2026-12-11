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
//! What lights a window. In order: the floor an agent works on, warm;
//! floors lit cool from the foot by passing tests; dim red on floors whose
//! tests fail; then whole floors still lit from recent work, a share that
//! is the building and fades with time since its file was written,
//! warm or cool by floor, some behind blinds, a few flickering; and on a
//! tall tower one accent floor near the top in the colour of its district.
//! Most windows are dark.

use nonos_city::render::building::scramble;

use super::building::Spec;
use super::palette::*;

/// Light from a window lit by passing tests, and from one where an agent
/// works.
pub const TESTED: u32 = mix(LAMP, CYAN, 120);
pub const WORKED: u32 = LAMP;

/// The share of the floors of a building lit from recent work at its warmest,
/// of 256: each building is one of these.
const OCCUPANCY: [u32; 4] = [20, 60, 110, 170];

/// The share of `s` floors lit from recent work, of 256: all the rooms
/// read of its warmth.
pub fn share(s: &Spec) -> u32 {
    s.state.warm * OCCUPANCY[(s.seed % 4) as usize] / 256
}

/// The floors of `s` its warmth lights, by count: a floor is lit from work
/// when the draw of its storey falls under the share, so the count names the
/// set, and the rooms read the warmth through nothing else.
pub fn warm_floors(s: &Spec) -> u32 {
    let share = share(s);
    (0..s.floors.max(0) as u32).filter(|&f| scramble(s.seed, 99, f) % 256 < share).count() as u32
}

/// A lit window light and how strongly it burns, of 256, or None when
/// it is dark. `row` is the pixel row within the pane.
pub fn room(s: &Spec, floor: i64, col: i64, row: i64) -> Option<(u32, u32)> {
    let cell = scramble(s.seed, col as u32, floor as u32);
    let storey = scramble(s.seed, 99, floor as u32);
    if s.state.busy && floor == (s.seed >> 5) as i64 % s.state.risen.max(1) {
        return Some((WORKED, 256));
    }
    if floor < s.state.lit && !cell.is_multiple_of(7) {
        return Some((TESTED, 230));
    }
    if s.state.failing && floor >= s.state.lit && cell.is_multiple_of(3) {
        return Some((ramp(RED).glow, 220));
    }
    if s.floors >= 12 && floor == s.floors - 2 {
        let accent = if s.style.is_multiple_of(2) { CYAN } else { AMBER };
        return (!cell.is_multiple_of(4)).then_some((accent, 240));
    }
    let share = share(s);
    // By residues, so the sum cannot overflow and the flicker follows the
    // tick modulo 7 alone (tower_kept.rs keeps a tower seven).
    let flicker = cell.is_multiple_of(19) && (s.state.tick % 7 + cell % 7).is_multiple_of(7);
    if storey % 256 >= share || cell.is_multiple_of(5) || flicker {
        return None;
    }
    let inside = if storey.is_multiple_of(3) {
        mix(INK, CYAN, 50)
    } else {
        mix(LAMP, AMBER, (storey >> 8) % 60)
    };
    let blinds = storey.is_multiple_of(4) && row % 2 == 1;
    Some((inside, if blinds { 90 } else { 150 + cell % 70 }))
}
