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
//! Name tags over the agents in the street: a small pill over each marker
//! in sight with its number and the file it is writing, the picked agent
//! brighter, the nearest drawn last so it sits on top.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::render::palette::agent;
use nonos_city::City;

use super::style::*;

/// How tall a tag is, and the most of its width a file name may take.
const HIGH: u32 = 22;
const WIDEST: i32 = 240;

/// `marks` are where the marker shows of each agent on the screen, with the
/// agent place in the list of the city.
pub fn paint(fb: &mut PaintBuffer, city: &City, marks: &[(i32, i32, usize)], picked: usize) {
    for &(mx, my, who) in marks {
        let Some(a) = city.agents.get(who) else { continue };
        let file = a.building.and_then(|b| city.buildings.get(b));
        let name = file.map(|b| b.path.rsplit('/').next().unwrap_or(&b.path));
        let line = match name {
            Some(n) => format!("{}  {}", a.id, n),
            None => format!("{}", a.id),
        };
        let w = (fb.measure_ttf(&line, small()).min(off(WIDEST)) + off(30)) as u32;
        let x = (mx - w as i32 / 2).clamp(0, fb.width.saturating_sub(w) as i32) as u32;
        let Ok(y) = u32::try_from(my - off(HIGH as i32 + 14)) else { continue };
        if y + HIGH > fb.height {
            continue;
        }
        glass(fb, x, y, w, HIGH);
        dot(fb, x + px(9), y + px(7), agent(a.id));
        let ink = if who == picked { ink() } else { muted() };
        fb.text_ttf(x as i32 + off(22), y as i32 + off(4), &line, ink, small());
    }
}
