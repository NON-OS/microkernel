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
//! The line of the card on the release being rebuilt elsewhere, wrapped:
//! the accent when bonded machines rebuilt it, muted otherwise.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::metrics::metrics;
use crate::store::listing::Listing;
use crate::store::rebuilt::said;

/// The step of a line and the air after the block, in logical pixels.
const LINE: u32 = 20;
const AFTER: u32 = 4;

/// Paints from `top` and returns where the next part starts.
pub fn paint(fb: &mut PaintBuffer, listing: &Listing, (left, room): (u32, u32), top: i32) -> i32 {
    let Some((sentence, good)) = said(listing.known.rebuilt) else { return top };
    let (r, m, s) = (roles(), metrics(), scale());
    let colour = if good { r.accent } else { r.muted };
    let mut top = top;
    for (start, end) in text::wrap(sentence, room, m.small_px) {
        text::left(fb, left, top, &sentence[start..end], colour, m.small_px);
        top += s.px(LINE) as i32;
    }
    top + s.px(AFTER) as i32
}
