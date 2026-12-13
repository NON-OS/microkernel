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
//! The top left: the name of the city, the four modes, the one in play lit.

use nonos_app_skeleton::PaintBuffer;

use super::style::*;
use crate::city::mode::Mode;

const WIDTH: u32 = 470;

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

pub fn paint(fb: &mut PaintBuffer, mode: Mode) {
    let (x, y) = (margin(), margin());
    glass(fb, x, y, width(), px(92));
    fb.text_ttf((x + pad()) as i32, (y + px(12)) as i32, "NØNOS", ACCENT, small());
    fb.text_ttf((x + pad()) as i32, (y + px(26)) as i32, "City", INK, title());
    let mut cx = x + pad();
    let modes = [
        (Mode::Work, "W  Work"),
        (Mode::Watch, "Q  City"),
        (Mode::Command, "C  Command"),
        (Mode::Spectate, "S  Spectate"),
        (Mode::Street, "E  Street"),
    ];
    for (m, label) in modes {
        cx += chip(fb, cx, y + px(58), label, m == mode) + px(6);
    }
}
