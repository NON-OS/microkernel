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
//! Street: the keys to walk by, and the agent picked, with the file it is
//! working on.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::City;

use super::style::*;

pub const WIDTH: u32 = 380;

pub fn paint(fb: &mut PaintBuffer, city: &City, picked: usize) {
    let x = (fb.width.saturating_sub(WIDTH)) / 2;
    let y = MARGIN;
    glass(fb, x, y, WIDTH, 64);
    let keys = "Arrows or WASD walk  ·  Tab next agent  ·  E map";
    fb.text_ttf((x + PAD) as i32, (y + PAD) as i32, keys, MUTED, SMALL);
    let line = match city.agents.get(picked) {
        Some(a) => {
            let file = a.building.and_then(|b| city.buildings.get(b)).map(|b| b.path.as_str());
            match (a.halted, file) {
                (true, _) => format!("Agent {} is halted by the owner", a.id),
                (false, Some(path)) => format!("Agent {} is writing {}", a.id, path),
                (false, None) => format!("Agent {} is waiting by the hall", a.id),
            }
        }
        None => format!("{} agents in the city", city.agents.len()),
    };
    fb.text_ttf((x + PAD) as i32, (y + PAD + 22) as i32, &line, INK, BODY);
}
