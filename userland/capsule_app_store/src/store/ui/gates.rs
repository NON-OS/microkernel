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

//! Why the selected listing can or cannot be installed: one row per gate.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Ink, Rect, Row};

use crate::store::market::{Readiness, GATES};
use crate::store::reasons::mark;
use crate::store::verdict::Verdict;

use super::bytes::as_str;
use super::gate_fit::shown;
use super::metrics::metrics;

/// How far the installed note drops the first gate, in logical pixels.
const INSTALLED_DROP: u32 = 24;

/// Paints and returns the y just below the last gate, drawing no row below
/// `bottom`. The verdict itself is the sentence above and the card's
/// button, so it is not repeated here. Each gate is a `Row` across the
/// pane, which pads itself to the text column `left` and `room` describe.
pub fn paint(
    fb: &mut PaintBuffer,
    (left, room): (u32, u32),
    span: (i32, i32),
    r: &Readiness,
) -> i32 {
    let ((mut top, bottom), m, muted) = (span, metrics(), roles().muted);
    if Verdict::of(r) == Verdict::Installed {
        /* The package gate below will read as a failure. */
        text::left(fb, left, top, "in this image; nothing to fetch", muted, m.small_px);
        top += scale().px(INSTALLED_DROP) as i32;
    }
    let (x, w, row_h) = (left.saturating_sub(m.detail_pad), room + m.detail_pad * 2, m.gate_row_h);
    let n = GATES.len().min(r.gates.len());
    let (rows, more) = shown(&r.gates[..n], (bottom - top).max(0) as usize / row_h as usize);
    for i in rows {
        let pass = r.gates[i];
        let ink = if pass { Ink::Ok } else { Ink::Danger };
        let at = Rect { x, y: top.max(0) as u32, w, h: row_h };
        let said = as_str(mark(i, pass, r.bond));
        Row::new(as_str(GATES[i])).value(said).value_ink(ink).draw(fb, at);
        top += row_h as i32;
    }
    if more > 0 {
        let line = alloc::format!("and {more} more checks");
        text::left(fb, left, top, &line, muted, m.small_px);
        top += row_h as i32;
    }
    top
}
