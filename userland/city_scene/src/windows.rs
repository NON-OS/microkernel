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
//! Which of the windows of a tower are lit, from what the records say of its
//! file: an agent at work there lights every pane, and otherwise its task
//! passing tests light that share of them, spread over the tower.

use nonos_city::render::building::scramble;
use nonos_city::City;

/// The size of a window in image pixels, for spreading the lit share.
const CELL: (usize, usize) = (12, 14);

/// The tower light: its tests' passing share of 256, if run, and whether
/// an agent works at it now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Light {
    pub share: Option<u32>,
    pub busy: bool,
}

pub fn light(city: &City, building: usize) -> Light {
    let b = &city.buildings[building];
    let task = city.tasks.get(&b.task).filter(|t| t.tested_ms.is_some());
    let share = task.map(|t| (t.passed * 256).checked_div(t.passed + t.failed).unwrap_or(0));
    let busy = city.agents.iter().any(|a| a.building == Some(building) && !a.halted);
    Light { share, busy }
}

/// Whether the pane at image pixel (x, y) of a tower is lit.
pub fn lit(l: Light, building: usize, (x, y): (usize, usize)) -> bool {
    if l.busy {
        return true;
    }
    let cell = scramble(building as u32, (x / CELL.0) as u32, (y / CELL.1) as u32);
    l.share.is_some_and(|s| cell % 256 < s)
}
