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
//! The second line of a card: a download progress, a tier model, or the
//! the origin of listing.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::line_extra;
use nonos_toolkit::widgets::{Ink, Label, Rect};

use crate::status_wire::Status;
use crate::store::listing::Listing;
use crate::store::model_card::model_line;
use crate::store::model_weights::MODEL_WEIGHTS;
use crate::store::route_offer::progress_line;

use super::super::bytes::as_str;
use super::super::metrics::metrics;

/// How far below a card top the line starts, in logical pixels.
const SUB_TOP: u32 = 34;

/// The line at `text_x` in the card whose top is `y`, cut to `room`.
pub(super) fn subtitle(
    fb: &mut PaintBuffer,
    l: &Listing,
    fetch: Option<Status>,
    (text_x, y): (u32, u32),
    room: u32,
) {
    /*
     * A Qwen tier says what it downloads and the memory it needs, and while
     * its model comes, how far it has come (`route_offer::progress_line`).
     */
    let (progress, model) = (fetch.map(|s| progress_line(&s)), model_line(&l.id, MODEL_WEIGHTS));
    let (line, ink) = match (&progress, &model) {
        (Some(p), _) => (p.as_str(), Ink::Accent),
        (None, Some(m)) => (as_str(m), Ink::Muted),
        (None, None) => (as_str(l.source.origin()), Ink::Muted),
    };
    let sub = Label::new(line).ink(ink);
    // Under the name, however much the chosen text size has grown it.
    let top = y + scale().px(SUB_TOP) + line_extra(metrics().name_px);
    sub.draw(fb, Rect { x: text_x, y: top, w: room, h: sub.size().1 });
}
