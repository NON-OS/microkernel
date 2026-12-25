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
//! The fault line: what went wrong last, in ember over the time slider,
//! with how many there have been, until it is old.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::style::*;
use crate::city::fault::Fault;

/// What the pill says of `fault`, raised `count` times.
pub fn text(fault: Fault, count: u32) -> String {
    match count {
        1 => format!("{}: {}.", fault.what(), fault.why()),
        n => format!("{}: {}. ({n} so far)", fault.what(), fault.why()),
    }
}

/// The pill's lines in a window `width` wide: one, as wide as its words,
/// where they fit across the window; else broken at spaces.
pub fn lines(text: &str, width: u32) -> Vec<String> {
    let room = width.saturating_sub(2 * margin() + 2 * pad()) as i32;
    super::words::lines(text, room)
}

/// The pill's place in a window `width` by `height`, for `lines` lines of
/// `widest` pixels: its foot just over the time slider, which sits over the
/// keys, and growing upward a line at a time.
pub fn rect(width: u32, height: u32, n: usize, widest: u32) -> super::layout::Rect {
    let keys = super::keys::band(width);
    let tall = 28 + 18 * n.saturating_sub(1) as u32;
    let y = height.saturating_sub(margin() + super::slider::height(width) + px(keys + 8 + tall));
    (margin(), y.max(margin()), widest + pad() * 2, px(tall))
}

pub fn paint(fb: &mut PaintBuffer, fault: Fault, count: u32) {
    let text = text(fault, count);
    let lines = lines(&text, fb.width);
    let widest = lines.iter().map(|l| fb.measure_ttf(l, small()).max(0) as u32).max().unwrap_or(0);
    let (x, y, w, h) = rect(fb.width, fb.height, lines.len(), widest);
    glass(fb, x, y, w, h);
    for (i, line) in lines.iter().enumerate() {
        let ly = y as i32 + off(7 + 18 * i as i32);
        fb.text_ttf((x + pad()) as i32, ly, line, ember(), small());
    }
}
