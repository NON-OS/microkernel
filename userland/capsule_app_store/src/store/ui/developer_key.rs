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

//! The developer key row of an app built on this machine: the label, then
//! the key id on as many lines as the pane needs, every digit drawn.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::metrics::metrics;
use crate::store::developer_key::{shown, LABEL};
use crate::store::listing::Listing;

/// The step of a line and the air after the id, in logical pixels.
const LINE: u32 = 20;
const AFTER_KEY: u32 = 4;

/// Paints from `top` and returns where the next part starts; a listing not
/// built on this machine paints nothing.
pub fn paint(
    fb: &mut PaintBuffer,
    listing: &Listing,
    key: &[u8; 32],
    (left, room): (u32, u32),
    top: i32,
) -> i32 {
    let Some(id) = shown(&listing.id, key) else {
        return top;
    };
    let (r, m, s) = (roles(), metrics(), scale());
    let step = s.px(LINE) as i32;
    text::left(fb, left, top, LABEL, r.muted, m.small_px);
    let mut top = top + step;
    for (start, end) in text::wrap_hard(&id, room, m.small_px) {
        text::left(fb, left, top, &id[start..end], r.text_2, m.small_px);
        top += step;
    }
    top + s.px(AFTER_KEY) as i32
}
