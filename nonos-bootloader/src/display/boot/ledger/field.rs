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

//! The field: black, the twelve column hairlines of the shared frame grid,
//! a registration mark in each corner, and the telemetry row along the
//! foot.

use super::model::Ledger;
use crate::display::gop::{fill_rect, get_dimensions, vline};
use crate::display::ink::label;
use crate::display::ink::palette::TEXT_3;
use nonos_brand_spec::grid::frame::{
    COLUMNS, GUTTER_MILLI, HAIRLINE, MARGIN_MILLI, MARK, MARK_ARM_MILLI,
};

/// The left edge of the content and the width of one column with its
/// gutter, in pixels.
pub fn columns() -> (u32, u32, u32) {
    let (w, _) = get_dimensions();
    let margin = w * MARGIN_MILLI / 1000;
    let gutter = w * GUTTER_MILLI / 1000;
    let col = (w - 2 * margin + gutter) / COLUMNS;
    (margin, col, gutter)
}

pub fn draw(l: &Ledger) {
    let (w, h) = get_dimensions();
    let (margin, col, gutter) = columns();
    for i in 0..=COLUMNS {
        let x = margin + i * col - if i == 0 { 0 } else { gutter };
        vline(x.min(w - 1), 0, h, HAIRLINE);
    }
    /* A registration mark in each corner: two arms meeting at the margin. */
    let arm = h * MARK_ARM_MILLI / 1000;
    let inset = margin / 2;
    let weight = (h / 1080).max(1);
    for (cx, sx) in [(inset, 1i32), (w - inset, -1)] {
        for (cy, sy) in [(inset, 1i32), (h - inset, -1)] {
            let x = if sx > 0 { cx } else { cx - arm };
            let y = if sy > 0 { cy } else { cy - arm };
            fill_rect(x, cy.saturating_sub(weight / 2), arm, weight, MARK);
            fill_rect(cx.saturating_sub(weight / 2), y, weight, arm, MARK);
        }
    }
    /* Telemetry: release, commit, mode and time, in one mono row. */
    let y = h - margin
        + (margin - crate::display::ink::metrics(crate::display::ink::Style::Mono).line) / 2;
    label(margin, y.min(h - 1), l.telemetry.as_bytes(), TEXT_3);
}
