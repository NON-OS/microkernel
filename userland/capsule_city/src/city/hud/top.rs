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

use core::ops::Range;

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::paint::measure_ttf;

use super::style::*;
use crate::city::mode::Mode;

const WIDTH: u32 = 470;

/// The least width the card takes to stand beside the numbers: room for
/// its widest chip, the chips wrapping onto more rows.
const BESIDE_MIN: u32 = 260;

/// The width the City opens at, at one to one (manifest.rs `WIDTH`): a
/// window narrower than this is tiled, as half a screen is.
const OPENS_W: u32 = 1280;

/// The width of the panel at the scale of the display, in a window
/// `window` wide: no wider than the window has room for, and clear of the
/// numbers at the top right (numbers.rs) in a window narrower than the
/// City opens at, as half a screen is, wherever it holds both side by side.
pub fn width(window: u32) -> u32 {
    let whole = window.saturating_sub(2 * margin());
    let beside = window.saturating_sub(3 * margin() + super::numbers::width());
    let tiled = window < scale().px(OPENS_W);
    let room = if tiled && beside >= px(BESIDE_MIN) { beside } else { whole };
    px(WIDTH).min(room)
}

/// The width of a mode's chip, as style.rs draws it.
fn chip_w(label: &str) -> u32 {
    measure_ttf(label, small()).max(0) as u32 + px(20)
}

/// The chips on each row, in a window `window` wide: as many on a row as
/// the panel has room for, in order.
fn rows(window: u32) -> Vec<Range<usize>> {
    let room = width(window).saturating_sub(2 * pad());
    let mut out = Vec::new();
    let (mut from, mut used) = (0, 0);
    for (i, (_, label)) in MODES.iter().enumerate() {
        let w = chip_w(label);
        if i > from && used + px(6) + w > room {
            out.push(from..i);
            (from, used) = (i, w);
        } else {
            used += if i > from { px(6) } else { 0 } + w;
        }
    }
    out.push(from..MODES.len());
    out
}

/// The height of the panel at the scale of the display, in a window
/// `window` wide: a row taller for each row of chips past the first.
pub fn height(window: u32) -> u32 {
    let more = rows(window).len().saturating_sub(1) as u32;
    px(92) + more * (pill_h() + px(6))
}

/// The labels of the modes, in the order the chips show them.
const MODES: [(Mode, &str); 5] = [
    (Mode::Work, "W  Work"),
    (Mode::Watch, "Q  City"),
    (Mode::Command, "C  Command"),
    (Mode::Spectate, "S  Spectate"),
    (Mode::Street, "E  Street"),
];

/// Where the words of the panel end: past its last chip, the glass is bare.
pub fn words_end(fb: &PaintBuffer) -> u32 {
    let row_w = |r: Range<usize>| {
        let chips: u32 = MODES[r].iter().map(|(_, l)| chip_w(l) + px(6)).sum();
        chips.saturating_sub(px(6))
    };
    let widest = rows(fb.width).into_iter().map(row_w).max().unwrap_or(0);
    margin() + pad() + widest
}

pub fn paint(fb: &mut PaintBuffer, mode: Mode) {
    let (x, y) = (margin(), margin());
    glass(fb, x, y, width(fb.width), height(fb.width));
    fb.text_ttf((x + pad()) as i32, (y + px(12)) as i32, "NØNOS", accent(), small());
    fb.text_ttf((x + pad()) as i32, (y + px(26)) as i32, "City", ink(), title());
    for (r, row) in rows(fb.width).into_iter().enumerate() {
        let mut cx = x + pad();
        let cy = y + px(58) + r as u32 * (pill_h() + px(6));
        for (m, label) in &MODES[row] {
            cx += chip(fb, cx, cy, label, *m == mode) + px(6);
        }
    }
}
