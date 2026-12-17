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

//! Why the selected listing can or cannot be installed: one row per gate,
//! each a sentence saying what the gate found.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use crate::store::gate_by::By;
use crate::store::gate_words::said;
use crate::store::market::{Readiness, GATES};
use crate::store::verdict::Verdict;

use super::bytes::as_str;
use super::gate_fit::shown;
use super::metrics::metrics;

/// How far the installed note drops the first gate, in logical pixels.
const INSTALLED_DROP: u32 = 24;

/// Paints and returns the y just below the last gate, drawing no row below
/// `bottom`. The verdict itself is the sentence above and the card
/// button, so it is not repeated here. Each gate is one line in the text
/// column `left` and `room` describe, in the colour of its verdict. A
/// release vouched for on this machine, or trusted from the chain, says so
/// on the gates its trust met.
pub fn paint(
    fb: &mut PaintBuffer,
    (left, room): (u32, u32),
    span: (i32, i32),
    (r, by): (&Readiness, By),
) -> i32 {
    let ((mut top, bottom), m, look) = (span, metrics(), roles());
    if Verdict::of(r) == Verdict::Installed {
        /* The package gate below will read as a failure. */
        text::left(fb, left, top, "in this image; nothing to fetch", look.muted, m.small_px);
        top += scale().px(INSTALLED_DROP) as i32;
    }
    let row_h = m.gate_row_h;
    let n = GATES.len().min(r.gates.len());
    let (rows, more) = shown(&r.gates[..n], (bottom - top).max(0) as usize / row_h as usize);
    for i in rows {
        let pass = r.gates[i];
        let ink = if pass { look.ok } else { look.danger };
        let line = text::truncate(as_str(said(i, pass, r.bond, by)), room, m.small_px);
        let y = text::centre_top(top.max(0) as u32, row_h, m.small_px);
        text::left(fb, left, y, &line, ink, m.small_px);
        top += row_h as i32;
    }
    if more > 0 {
        let line = alloc::format!("and {more} more checks");
        text::left(fb, left, top, &line, look.muted, m.small_px);
        top += row_h as i32;
    }
    top
}
