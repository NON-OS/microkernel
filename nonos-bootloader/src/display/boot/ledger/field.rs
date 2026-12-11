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

//! The field: black, the twelve column hairlines of the shared frame grid
//! inside 96 px margins, a registration mark at each corner of the content,
//! and the one telemetry row at the foot. Lengths are given at 1080 lines
//! and scale with the screen.

use super::model::Ledger;
use super::tone::{FAINT, HAIRLINE, REGISTER};
use crate::display::gop::{fill_rect, get_dimensions, vline};
use crate::display::ink::{at, role_metrics, set, Role};
use nonos_brand_spec::grid::frame::{COLUMNS, GUTTER_MILLI};

/// The outer margin.
pub fn margin() -> u32 {
    at(96)
}

/// The left edge of the content, the width of one column with its gutter,
/// and the gutter, in pixels.
pub fn columns() -> (u32, u32, u32) {
    let (w, _) = get_dimensions();
    let m = margin();
    let gutter = w * GUTTER_MILLI / 1000;
    (m, (w - 2 * m + gutter) / COLUMNS, gutter)
}

pub fn draw(l: &Ledger) {
    let (w, h) = get_dimensions();
    let (m, col, gutter) = columns();
    for i in 0..=COLUMNS {
        let x = m + i * col - if i == 0 { 0 } else { gutter };
        vline(x.min(w - 1), 0, h, HAIRLINE);
    }
    /* A registration mark, a cross 12 px wide, on each corner. */
    let (arm, t) = (at(12), at(1).max(1));
    for cx in [m, w - m] {
        for cy in [m, h - m] {
            fill_rect(cx - arm / 2, cy - t / 2, arm, t, REGISTER);
            fill_rect(cx - t / 2, cy - arm / 2, t, arm, REGISTER);
        }
    }
    /* Telemetry sits on the bottom margin, clear of the mark at its corner. */
    let line = role_metrics(Role::Telemetry).line;
    set(m, h - m - line - arm, l.telemetry.as_bytes(), Role::Telemetry, FAINT, 0);
}
