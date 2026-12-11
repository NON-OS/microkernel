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

pub const WIDTH: u32 = 384;

pub fn paint(fb: &mut PaintBuffer, mode: Mode) {
    let (x, y) = (MARGIN, MARGIN);
    glass(fb, x, y, WIDTH, 92);
    fb.text_ttf((x + PAD) as i32, (y + 12) as i32, "NØNOS", ACCENT, SMALL);
    fb.text_ttf((x + PAD) as i32, (y + 26) as i32, "City", INK, TITLE);
    let mut cx = x + PAD;
    let modes = [
        (Mode::Watch, "W  Watch"),
        (Mode::Command, "C  Command"),
        (Mode::Spectate, "S  Spectate"),
        (Mode::Street, "E  Street"),
    ];
    for (m, label) in modes {
        cx += chip(fb, cx, y + 58, label, m == mode) + 6;
    }
}
