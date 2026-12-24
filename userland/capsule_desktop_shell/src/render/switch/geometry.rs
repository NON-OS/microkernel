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
//! Where the switcher strip and its cells sit: one row, centred a little
//! above the middle of the screen, as many cells as the width holds, the
//! the window of the row following the run past the last that fits, and
//! under the row the name of the window the run is on, whole, and where it
//! stands among them all.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::render::layout::Rect;
use crate::render::measure_aa::measure_aa;
use crate::render::ui_font::{line_h, px, UI_PX};
use nonos_toolkit::widgets::text::wrap_hard_by;

/// A cell: the tile, the gap and the name under it, in logical pixels.
pub const CELL_W: u32 = 120;
pub const CELL_H: u32 = 116;
pub const TILE: u32 = 64;
/// The edge of the panel around the cells.
pub const PAD: u32 = 16;

/// A cell height: `CELL_H`, or the tile with its gaps above and below and
/// the line of the name under it when the chosen text size draws those taller.
pub fn cell_h() -> u32 {
    px(CELL_H).max(px(10 + TILE + 10) + line_h(UI_PX) + px(8))
}

/// The width of a cell whose names are at most `widest` wide: `CELL_W`, or
/// wider where the chosen text size draws a name wider than it holds, up
/// to twice as wide. A name wider still is cut in its cell, and read whole
/// in the caption under the row when the run is on it.
pub fn cell_w(widest: u32) -> u32 {
    px(CELL_W).max(widest + px(12)).min(px(2 * CELL_W))
}

/// How many cells `cw` wide show of `n` on a screen `w` wide.
pub fn fits(w: u32, n: usize, cw: u32) -> usize {
    let room = w.saturating_sub(px(2 * PAD + 2 * 24)) / cw.max(1);
    n.min(room.max(1) as usize)
}

/// The first window shown, keeping the window of the run `at` in the row: the
/// row starts at the first window until the run passes its last cell.
pub fn first(at: usize, shown: usize) -> usize {
    at.saturating_sub(shown.saturating_sub(1))
}

/// The words under the row: the name of the window the run is on, and which
/// of the `n` it is, as the strip shows them and a screen reader says them.
pub fn caption(name: &str, at: usize, n: usize) -> String {
    format!("{name}  {} of {n}", at + 1)
}

/// The width of the panel around `shown` cells `cw` wide on a screen `w` wide.
pub fn panel_w(w: u32, shown: usize, cw: u32) -> u32 {
    (px(2 * PAD) + shown as u32 * cw).min(w)
}

/// The caption broken into lines the panel `pw` wide holds, each whole: at
/// spaces, and a word with no room on a line between two characters.
pub fn caption_lines(text: &str, pw: u32) -> Vec<String> {
    let room = i32::try_from(pw.saturating_sub(px(2 * PAD))).unwrap_or(i32::MAX);
    let spans = wrap_hard_by(text, room, |t| measure_aa(t, UI_PX) as i32);
    spans.into_iter().map(|(s, e)| String::from(text[s..e].trim_end())).collect()
}

/// The height of `lines` lines of caption under the row.
pub fn caption_h(lines: usize) -> u32 {
    if lines == 0 {
        return 0;
    }
    px(8) + lines as u32 * line_h(UI_PX)
}

/// The panel around `shown` cells `cw` wide and `lines` lines of caption on
/// a `w` by `h` screen.
pub fn panel(w: u32, h: u32, shown: usize, lines: usize, cw: u32) -> Rect {
    let pw = panel_w(w, shown, cw);
    let ph = (px(2 * PAD) + cell_h() + caption_h(lines)).min(h);
    let y = (h.saturating_sub(ph) * 2 / 5).max(px(48)).min(h.saturating_sub(ph));
    Rect { x: w.saturating_sub(pw) / 2, y, w: pw, h: ph }
}

/// The `i`th cell shown (0 is the row first), `cw` wide.
pub fn cell(p: Rect, i: usize, cw: u32) -> Rect {
    let x = p.x + px(PAD) + i as u32 * cw;
    Rect { x, y: p.y + px(PAD), w: cw, h: cell_h() }
}
