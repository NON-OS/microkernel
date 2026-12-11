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
//! The top right: the city in numbers, each beside a dot in the colour the
//! city draws that thing in.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::Stats;

use nonos_city::render::palette::AGENTS;

use super::legend::BUILDING;
use super::style::*;

const WIDTH: u32 = 250;
const ROW: u32 = 20;

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

fn rows(s: &Stats) -> [(u32, &'static str, String); 7] {
    let power = if s.engine { "Engine" } else { "Machine" };
    [
        (AGENTS[0], "Agents", format!("{} at work of {}", s.working, s.agents)),
        (BUILDING, "Buildings", format!("{} in {} districts", s.buildings, s.districts)),
        (ACCENT, "Capsules", format!("{} running", s.capsules)),
        (EMBER, "Refusals", format!("{}", s.refusals)),
        (WARM, power, format!("{}.{}% load", s.load_permille / 10, s.load_permille % 10)),
        (SEALED, "Ships", format!("{} built", s.ships)),
        (MUTED, "Records", format!("{}", s.records)),
    ]
}

pub fn paint(fb: &mut PaintBuffer, s: &Stats) {
    let x = fb.width.saturating_sub(width() + margin());
    let y = margin();
    let list = rows(s);
    glass(fb, x, y, width(), pad() * 2 + px(ROW * list.len() as u32));
    for (i, (c, name, value)) in list.iter().enumerate() {
        let ry = y + pad() + px(i as u32 * ROW);
        dot(fb, x + pad(), ry + px(4), *c);
        fb.text_ttf((x + pad() + px(16)) as i32, ry as i32, name, MUTED, body());
        let vw = fb.measure_ttf(value, body()).max(0) as u32;
        fb.text_ttf((x + width() - pad() - vw) as i32, ry as i32, value, INK, body());
    }
}
