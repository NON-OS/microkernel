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
//! The legend: what each thing in the city is, shown on L.

use nonos_app_skeleton::PaintBuffer;

use nonos_city::render::material::{LIT, MATERIALS};
use nonos_city::render::palette::{self, HALL, PLANT_GLOW, SCAFFOLD, SMOKE, SPARK, WATER_GLINT};

use super::style::*;

/// The building swatch: the wall of the first of the materials of the renderer.
pub const BUILDING: u32 = MATERIALS[0].wall;

/// The swatch of each thing is the colour the renderer draws it in, taken from
/// the palette of the renderer so the two cannot drift apart.
pub const LINES: [(u32, &str, &str); 9] = [
    (BUILDING, "Building", "a file; it rises as it is written"),
    (SCAFFOLD, "Scaffolding", "an agent at work on it"),
    (LIT[0], "Lit windows", "its task's tests passing"),
    (SMOKE, "Cracks, smoke", "its task's tests failing"),
    (SPARK, "Spark", "a call the kernel refused"),
    (PLANT_GLOW, "Power plant", "the model engine's load"),
    (palette::SEALED, "Ship", "a finished build, sealed with a receipt"),
    (HALL, "Town hall", "the owner's approvals and treasury"),
    (WATER_GLINT, "Agora", "other cities met over Nym"),
];

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(380)
}

/// The height of the panel showing `lines` of its lines.
pub fn height(lines: usize) -> u32 {
    pad() * 2 + px(26 + 20 * lines as u32)
}

pub fn paint(fb: &mut PaintBuffer) {
    let h = height(LINES.len());
    let keys = super::keys::band(fb.width);
    let y = fb
        .height
        .saturating_sub(h + margin() + px(keys + 12) + super::slider::height(fb.width) + px(8));
    paint_lines(fb, (margin(), y), 0..LINES.len());
}

/// The lines `shown` of the legend, under its heading, its corner at `at`.
pub fn paint_lines(fb: &mut PaintBuffer, (x, y): (u32, u32), shown: core::ops::Range<usize>) {
    glass(fb, x, y, width(), height(shown.len()));
    fb.text_ttf((x + pad()) as i32, (y + pad()) as i32, "What you are seeing", ink(), body());
    for (i, (c, name, says)) in LINES.iter().enumerate().skip(shown.start).take(shown.len()) {
        let ry = y + pad() + px(26 + (i - shown.start) as u32 * 20);
        dot(fb, x + pad(), ry + px(4), *c);
        fb.text_ttf((x + pad() + px(16)) as i32, ry as i32, name, ink(), small());
        fb.text_ttf((x + pad() + px(120)) as i32, ry as i32, says, muted(), small());
    }
}
