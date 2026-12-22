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
//! The viewer's words: the system face at its body size, which the chosen
//! text size grows, as the rest of the desktop draws. A line steps by the
//! row the gallery's layout gives it, and a panel is as tall as its lines
//! and as wide as the widest of them needs.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::paint::measure_ttf;

use super::gallery::layout::{text_line, TEXT_PX};

/// A panel's inset round its text, and the least a panel is wide, logical.
pub const INSET_X: u32 = 8;
pub const INSET_Y: u32 = 6;
const PANEL_MIN_W: u32 = 260;

/// The size the viewer's text is drawn at, in drawing pixels.
pub fn px() -> f32 {
    scale().px(TEXT_PX) as f32
}

/// How far one line steps from the next, in drawing pixels.
pub fn line() -> u32 {
    scale().px(text_line())
}

/// How wide `text` draws.
pub fn width(text: &str) -> u32 {
    measure_ttf(text, px()).max(0) as u32
}

/// Line `i` of a panel whose top is `top`.
pub fn line_y(top: u32, i: u32) -> u32 {
    top + scale().px(INSET_Y) + i * line()
}

/// A panel holding `lines` lines.
pub fn panel_h(lines: u32) -> u32 {
    scale().px(2 * INSET_Y) + lines * line()
}

/// A panel wide enough for a line `widest` wide.
pub fn panel_w(widest: u32) -> u32 {
    scale().px(PANEL_MIN_W).max(widest + 2 * scale().px(INSET_X))
}

pub fn draw(fb: &mut PaintBuffer, x: u32, y: u32, text: &str, ink: u32) {
    let _ = fb.text_ttf(x as i32, y as i32, text, ink, px());
}
