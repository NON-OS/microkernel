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
        (accent(), "Capsules", format!("{} running", s.capsules)),
        (ember(), "Refusals", format!("{}", s.refusals)),
        (warm(), power, format!("{}.{}% load", s.load_permille / 10, s.load_permille % 10)),
        (ok_ink(), "Ships", format!("{} built", s.ships)),
        (muted(), "Records", format!("{}", s.records)),
    ]
}

/// How many rows the panel has.
pub const ROWS: usize = 7;

/// The height of the panel showing `rows` of its rows.
pub fn height(rows: usize) -> u32 {
    pad() * 2 + px(ROW * rows as u32)
}

pub fn paint(fb: &mut PaintBuffer, s: &Stats) {
    let x = fb.width.saturating_sub(width() + margin());
    paint_rows(fb, s, (x, margin()), 0..ROWS);
}

/// The rows `shown` of the panel, its corner at `at`.
pub fn paint_rows(
    fb: &mut PaintBuffer,
    s: &Stats,
    (x, y): (u32, u32),
    shown: core::ops::Range<usize>,
) {
    let list = rows(s);
    glass(fb, x, y, width(), height(shown.len()));
    for (i, (c, name, value)) in list.iter().enumerate().skip(shown.start).take(shown.len()) {
        let ry = y + pad() + px((i - shown.start) as u32 * ROW);
        dot(fb, x + pad(), ry + px(4), *c);
        fb.text_ttf((x + pad() + px(16)) as i32, ry as i32, name, muted(), body());
        let vw = fb.measure_ttf(value, body()).max(0) as u32;
        fb.text_ttf((x + width() - pad() - vw) as i32, ry as i32, value, ink(), body());
    }
}
