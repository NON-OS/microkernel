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

//! Where text is typed: the same bar as a selected row, with a caret.

use super::canvas::Canvas;
use super::ink::{put, surface, width, Style};
use super::layout::Layout;
use super::letters::Letters;
use super::theme::{BAR, ON_BAR};

/// `typed` at (the content column, `y`), its end always in view and the
/// caret after it; `empty` stands in its place until something is typed.
/// Returns the bottom edge.
pub fn draw(cv: &mut Canvas, y: u32, typed: &[u8], empty: &str) -> u32 {
    let l = cv.l;
    let top = bar(cv, &l, y);
    let letters = Letters::of(typed);
    let shown = letters.end(|s| width(&l, s, Style::Strong) + l.gap <= l.col_w);
    let end = put(cv, l.col_x, top, shown, Style::Strong, ON_BAR);
    caret(cv, &l, end, top, if typed.is_empty() { empty } else { "" });
    y + height(&l)
}

/// The same for `count` characters nobody may read: a dot for each, as many
/// as the bar holds.
pub fn hidden(cv: &mut Canvas, y: u32, count: usize, empty: &str) -> u32 {
    let l = cv.l;
    let top = bar(cv, &l, y);
    let (dot, pitch) = (l.px(9).max(4), l.px(15).max(6));
    let shown = (count as u32).min(l.col_w.saturating_sub(l.gap) / pitch);
    let mid = top + Style::Strong.step(&l) / 2 - dot / 2;
    for i in 0..shown {
        surface(cv).fill_round(l.col_x + i * pitch, mid, dot, dot, dot / 2, ON_BAR);
    }
    caret(cv, &l, l.col_x + shown * pitch, top, if count == 0 { empty } else { "" });
    y + height(&l)
}

const BAR_H: u32 = 76;

/// What the bar takes from the screen below its `y`.
pub fn height(l: &Layout) -> u32 {
    l.px(BAR_H)
}

/// The bar at `y`; returns the top of the line of text in it.
fn bar(cv: &mut Canvas, l: &Layout, y: u32) -> u32 {
    let h = height(l);
    cv.fill(l.col_x.saturating_sub(l.reach), y, l.col_w + 2 * l.reach, h, BAR);
    y + h.saturating_sub(Style::Strong.step(l)) / 2
}

fn caret(cv: &mut Canvas, l: &Layout, x: u32, top: u32, empty: &str) {
    let w = l.px(3).max(2);
    cv.fill(x + w / 2, top, w, Style::Strong.step(l), ON_BAR);
    put(cv, x + 4 * w, top, empty, Style::Body, ON_BAR);
}
