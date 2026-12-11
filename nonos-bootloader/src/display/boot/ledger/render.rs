// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Framebuffer rendering for the current ledger.

use super::{field, lines, stroke, Ledger};
use crate::display::gop::{fill_rect, get_dimensions, is_initialized};

/// Draw the whole screen for `l`.
pub fn draw_ledger(l: &Ledger) {
    if !is_initialized() {
        return;
    }
    let (w, h) = get_dimensions();
    fill_rect(0, 0, w, h, 0xFF00_0000);
    field::draw(l);
    stroke::draw(l);
    lines::draw(l);
}

/// Draw again only what an event changes: the band from the top of the mark
/// to below the lines, across the column, with the hairlines through it.
pub fn draw_band(l: &Ledger) {
    if !is_initialized() {
        return;
    }
    let (x0, x1) = lines::column();
    let (_, top, _, _) = stroke::place();
    let (rows, row) = lines::rows();
    let (bottom, h) = (rows + row * 8, get_dimensions().1);
    let (y, bh) = (top, bottom.min(h) - top);
    fill_rect(x0, y, x1 - x0, bh, 0xFF00_0000);
    field::hairlines(x0, y, x1 - x0, bh);
    stroke::draw(l);
    lines::draw(l);
}
