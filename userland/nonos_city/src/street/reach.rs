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
//! What the owner can reach on foot: the agent nearest them within arm
//! length, whom they can halt or set back to work, and the town hall
//! plaza, where the sealed suites wait for their approval.

use super::place::{plot_centre, TILE};
use super::rig::Walker;
use super::walk::where_is;
use crate::world::layout::{HALL_BLOCK, PLOTS};
use crate::world::City;

/// How near an agent must be for the owner to speak to it.
pub const REACH: i64 = 900;

/// The agent nearest `owner` at `now` within REACH, by its place in the
/// city list.
pub fn within_reach(city: &City, owner: &Walker, now: u64) -> Option<usize> {
    city.agents
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let d = where_is(city, a, now).0.minus(owner.at);
            (d.x.abs() + d.z.abs(), i)
        })
        .filter(|&(d, _)| d <= REACH)
        .min()
        .map(|(_, i)| i)
}

/// Whether `owner` stands on the town hall plaza or the pavement round it.
pub fn at_hall(owner: &Walker) -> bool {
    let mid = plot_centre(HALL_BLOCK, (PLOTS / 2, PLOTS / 2));
    let half = (PLOTS as i64 * TILE) / 2 + TILE / 2;
    (owner.at.x - mid.x).abs() <= half && (owner.at.z - mid.z).abs() <= half
}
