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
//! A building, worked out from the record of its file (art bible, section 7):
//! its lines give its floors, its size its footprint, its edits the tiers
//! it steps back in, its district its style, its identity the gear on its
//! roof, and its task its state: floors lit from the foot as tests pass, a
//! magenta trim while an agent works in it, a red beacon while its tests
//! fail, scaffolding while it still rises.

use nonos_city::render::building::scramble;
use nonos_city::City;

use super::crown::Crown;
pub use super::shape::{floors, landmark, tiers};

/// The height of a floor in pixels, the most floors a tower has, and how long
/// a new building takes to rise to its height.
pub const FLOOR: i64 = 6;
pub const MOST: i64 = 40;
pub const RISE_MS: u64 = 4000;
/// How long rooms stay lit after their file was last written.
pub const WARM_MS: u64 = 600_000;

/// How a building stands right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    /// Floors lit from the foot by passing tests.
    pub lit: i64,
    pub busy: bool,
    pub failing: bool,
    /// Floors standing so far, while it rises.
    pub risen: i64,
    /// How recently its file was written, 256 just now to 0 after WARM_MS:
    /// the share of its rooms still lit warm from the work.
    pub warm: u32,
    /// The clock in quarter seconds, for the flicker of a failing tube.
    pub tick: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    pub id: usize,
    pub seed: u32,
    pub floors: i64,
    /// Half the side of the footprint, in units.
    pub half: i64,
    /// Floors in each tier and how far each steps in.
    pub tiers: [(i64, i64); 3],
    pub style: usize,
    /// 0 new to 255 weathered.
    pub age: u32,
    pub state: State,
    /// The name its sign carries, and how many letters of it.
    pub sign: ([u8; super::sign::LETTERS], u8),
    pub crown: Crown,
    /// Setbacks its edits have earned, 0 to 3.
    pub steps: i64,
}

/// What building `id` looks like at the records' clock `now`, its windows
/// flickering on the decorative clock `deco`.
pub fn spec(city: &City, id: usize, (now, deco): (u64, u64), styles: usize) -> Spec {
    let b = &city.buildings[id];
    let seed = scramble(id as u32, b.district as u32, 77);
    // The files of a district rise with how much the district holds, so the
    // busiest districts stand as a downtown.
    let scale = 8 + (city.districts[b.district].buildings.min(48) as i64) / 4;
    let floors = (floors(b.lines) * scale / 8).min(MOST);
    let half = 4 + (b.size.min(20_000) as i64 * 3 / 20_000) + (seed % 2) as i64;
    let steps = (b.edits as i64).min(9) / 3;
    let name = &city.districts[b.district].name;
    let style =
        name.bytes().fold(7u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)) as usize % styles;
    let crown = match (style, seed % 2) {
        (2, _) => Crown::Spire,
        (3, _) => Crown::Overhang,
        (0, 0) => Crown::Billboard,
        _ => Crown::Flat,
    };
    let tiers = tiers(floors, steps, crown);
    let age = (now.saturating_sub(b.born_ms) / 4000).min(255) as u32;
    let task = city.tasks.get(&b.task).filter(|t| t.tested_ms.is_some());
    let lit = task.map_or(0, |t| {
        (floors * t.passed as i64).checked_div((t.passed + t.failed) as i64).unwrap_or(0)
    });
    let state = State {
        lit,
        busy: city.agents.iter().any(|a| a.building == Some(id) && !a.halted),
        failing: task.is_some_and(|t| t.failed > 0),
        risen: (floors * now.saturating_sub(b.born_ms).min(RISE_MS) as i64 / RISE_MS as i64).max(1),
        warm: (256 - now.saturating_sub(b.edited_ms).min(WARM_MS) * 256 / WARM_MS) as u32,
        // The quarter seconds start at one moment for every building, each
        // at a phase of its own: the flickers all change on one frame, and
        // the frames between relight nothing a flicker moved.
        tick: (deco / 250 + (seed % 7) as u64) as u32,
    };
    let sign = super::sign::letters(&b.path);
    Spec { id, seed, floors, half, tiers, style, age, state, sign, crown, steps }
}
