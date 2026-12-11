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
//! The crowd: every agent where its records put it and what it is doing.
//! An edit sends it walking the street grid from the door it left to the
//! next at the pace of a walker; then it works at that door; it stands blocked
//! while the user has it halted, celebrates for a moment when its task
//! tests have just all passed, and with no task it waits by the town hall.

use alloc::vec::Vec;
use nonos_city::world::layout::{HALL_BLOCK, PLOTS};
use nonos_city::City;
use nonos_eventlog::Role;

use super::building::spec;
use super::iso::TILE;
use super::paths::{along, route};
use super::render::plot;
use super::style::STYLES;

/// Units a second on foot, the longest a walk is drawn for, and how long
/// a celebration lasts.
pub const PACE: i64 = 64;
pub const LONGEST_MS: i64 = 20_000;
pub const CHEER_MS: u64 = 2500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doing {
    Walking,
    Working,
    Blocked,
    Celebrating,
    Waiting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Person {
    pub agent: usize,
    pub at: (i64, i64),
    pub doing: Doing,
    pub planner: bool,
    /// Steps taken, for the stride, and the number of the agent for its plate.
    pub steps: i64,
    pub id: u16,
}

/// Where an agent stands for `building`: before its door, or for none, in
/// the line before the town hall.
pub fn door(city: &City, building: Option<usize>, id: u16, now: u64) -> (i64, i64) {
    let lane = (id as i64 % 3 - 1) * 3;
    match building {
        Some(b) => {
            let (u, v) = plot(city, b);
            (u + lane, v + spec(city, b, (now, 0), STYLES.len()).half + 2)
        }
        None => {
            let (bx, by) = nonos_city::world::layout::block_origin(HALL_BLOCK);
            let (u, v) = ((bx + PLOTS / 2) as i64 * TILE, (by + PLOTS) as i64 * TILE - 2);
            (u + (id as i64 % 12) * 4, v - (id as i64 / 12) * 4)
        }
    }
}

pub fn crowd(city: &City, now: u64) -> Vec<Person> {
    let mut out = Vec::with_capacity(city.agents.len());
    for (i, a) in city.agents.iter().enumerate() {
        let to = door(city, a.building, a.id, now);
        let path = route(door(city, a.from, a.id, now), to);
        let len: i64 =
            path.windows(2).map(|w| (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs()).sum();
        let walked = (now.saturating_sub(a.moved_ms) as i64 * PACE / 1000).min(len);
        let took = len * 1000 / PACE;
        let task = a.task.and_then(|t| city.tasks.get(&t));
        let cheer = task.is_some_and(|t| {
            t.failed == 0
                && t.passed > 0
                && t.tested_ms.is_some_and(|m| now.saturating_sub(m) < CHEER_MS)
        });
        let doing = match () {
            _ if a.halted => Doing::Blocked,
            _ if walked < len && took < LONGEST_MS => Doing::Walking,
            _ if cheer => Doing::Celebrating,
            _ if a.building.is_some() => Doing::Working,
            _ => Doing::Waiting,
        };
        let at = if doing == Doing::Walking { along(&path, walked) } else { to };
        out.push(Person {
            agent: i,
            at,
            doing,
            planner: a.role == Role::Planner,
            steps: walked / 3,
            id: a.id,
        });
    }
    out
}
