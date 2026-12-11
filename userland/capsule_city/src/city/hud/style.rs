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
//! The look of the display: glass panels over the night, set in the city
//! palette, with type in three sizes.

use nonos_app_skeleton::PaintBuffer;

pub const GLASS: u32 = 0xB80C_1022;
pub const EDGE: u32 = 0x40A0_B8FF;
pub const INK: u32 = 0xFFEC_EEF6;
pub const MUTED: u32 = 0xFF9A_A2B8;
pub const ACCENT: u32 = 0xFF4F_D8E8;
pub const WARM: u32 = 0xFFFF_C46A;
pub const EMBER: u32 = 0xFFFF_5A36;
pub const SEALED: u32 = 0xFF5E_E0A0;
pub const GOLD: u32 = 0xFFE8_C060;

pub const SMALL: f32 = 12.0;
pub const BODY: f32 = 14.0;
pub const TITLE: f32 = 22.0;

/// Space between the screen edge and a panel, and inside a panel.
pub const MARGIN: u32 = 18;
pub const PAD: u32 = 14;
pub const RADIUS: u32 = 12;

pub fn glass(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, h: u32) {
    fb.fill_round(x, y, w, h, RADIUS, GLASS);
    fb.stroke_round(x, y, w, h, RADIUS, 1, EDGE);
}

/// A rounded chip with `label`, filled when `on`; its width.
pub fn chip(fb: &mut PaintBuffer, x: u32, y: u32, label: &str, on: bool) -> u32 {
    let w = fb.measure_ttf(label, SMALL).max(0) as u32 + 20;
    if on {
        chip_filled(fb, x, y, label, ACCENT);
    } else {
        fb.stroke_round(x, y, w, 24, 12, 1, 0x60A0_B8FF);
        fb.text_ttf(x as i32 + 10, y as i32 + 5, label, MUTED, SMALL);
    }
    w
}

/// A dot of colour `c` before a figure, as the city draws that thing.
pub fn dot(fb: &mut PaintBuffer, x: u32, y: u32, c: u32) {
    fb.fill_round(x, y, 8, 8, 4, c);
}

/// A filled chip in colour `c`, its label dark on it; its width.
pub fn chip_filled(fb: &mut PaintBuffer, x: u32, y: u32, label: &str, c: u32) -> u32 {
    let w = fb.measure_ttf(label, SMALL).max(0) as u32 + 20;
    fb.fill_round(x, y, w, 24, 12, c);
    fb.text_ttf(x as i32 + 10, y as i32 + 5, label, 0xFF06_1018, SMALL);
    w
}
