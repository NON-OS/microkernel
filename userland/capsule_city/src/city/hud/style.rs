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
//! The look of the display: glass panels over the night in the NØNOS design
//! the colours of system, spacing and corners (nonos_toolkit::design), so the
//! City looks like the rest of the system. The panels are the brand Ink
//! surface seen through; the accent is NØNOS Cyan.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::roles::INK as R;
use nonos_toolkit::design::size::{CARD_RADIUS, PILL_H};
use nonos_toolkit::design::spacing::SPACE;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::MIN_UI_PX;

/// `c` seen through, at `alpha` of 255.
pub const fn through(c: u32, alpha: u32) -> u32 {
    (alpha << 24) | (c & 0x00FF_FFFF)
}

pub const GLASS: u32 = through(R.surface, 0xB8);
pub const EDGE: u32 = R.rule;
pub const INK: u32 = R.text;
pub const MUTED: u32 = R.text2;
pub const ACCENT: u32 = R.accent;
pub const WARM: u32 = R.warn;
pub const EMBER: u32 = R.bad;
pub const SEALED: u32 = R.ok;
/// What waits on the owner: the warning role, as the amber of the city is.
pub const GOLD: u32 = R.warn;
/// A picked row fill, and the empty track of the slider.
pub const SELECT: u32 = R.select;
pub const TRACK: u32 = R.rule;
/// Dark type on a filled chip or banner.
pub const ON_FILL: u32 = R.on_accent;
/// The districts of the map, alternating between the raised and the plain surface.
pub const DISTRICTS: [u32; 2] = [R.raised, R.surface];

/// Type from the design system: small text at its readable floor, body and
/// titles at their text roles.
pub const SMALL: f32 = MIN_UI_PX;
pub const BODY: f32 = TextRole::Body.px();
pub const TITLE: f32 = TextRole::Title.px();

/// Space between the screen edge and a panel, and inside a panel.
pub const MARGIN: u32 = SPACE[3] as u32;
pub const PAD: u32 = SPACE[3] as u32;
pub const RADIUS: u32 = CARD_RADIUS;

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
        fb.stroke_round(x, y, w, PILL_H, PILL_H / 2, 1, R.edge);
        fb.text_ttf(x as i32 + 10, y as i32 + 6, label, MUTED, SMALL);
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
    fb.fill_round(x, y, w, PILL_H, PILL_H / 2, c);
    fb.text_ttf(x as i32 + 10, y as i32 + 6, label, R.on_accent, SMALL);
    w
}
