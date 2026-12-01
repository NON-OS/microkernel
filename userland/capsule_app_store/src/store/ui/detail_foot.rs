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
//! The foot of the detail pane: the operator's note and the measurement.
//! The note wraps inside the pane, as the description does, and no line is
//! drawn past the pane's foot, so a long note is never cut off at the edge.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::bytes::as_str;
use super::hex::short;
use super::metrics::metrics;
use crate::store::listing::Listing;

/// The most lines the note takes.
const NOTE_LINES: usize = 3;
/// A line's step and the air after the note, in logical pixels.
const LINE: u32 = 20;
const AFTER_NOTE: u32 = 4;

/// Paints from `span`'s top, no line past its foot.
pub fn paint(fb: &mut PaintBuffer, listing: &Listing, (left, room): (u32, u32), span: (i32, i32)) {
    let ((mut top, bottom), m, s, muted) = (span, metrics(), scale(), roles().muted);
    let step = s.px(LINE) as i32;
    let foot = bottom - step;
    if let Some(r) = listing.known.release.as_ref().filter(|r| !r.note.is_empty()) {
        let note = as_str(&r.note);
        for (start, end) in text::wrap(note, room, m.small_px).into_iter().take(NOTE_LINES) {
            if top > foot {
                return;
            }
            text::left(fb, left, top, &note[start..end], muted, m.small_px);
            top += step;
        }
        top += s.px(AFTER_NOTE) as i32;
    }
    let mut line = b"measurement  ".to_vec();
    line.extend_from_slice(&short(&listing.measurement));
    if top <= foot {
        text::left(fb, left, top, as_str(&line), muted, m.small_px);
    }
}
