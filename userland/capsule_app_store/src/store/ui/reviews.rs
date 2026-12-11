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

//! The reviews on the card: the heading, the average and the count, each of
//! the newest reviews in at most two lines at the width of the pane, and the
//! sentence on what a review is. Nothing is shown before the market answers.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::bytes::as_str;
use super::metrics::metrics;
use crate::store::listing::Listing;
use crate::store::reviews::{headline, said_line, HEADING, SIGNED};

/// The step of a line, the air after the block, and the lines a review takes.
const LINE: u32 = 20;
const AFTER: u32 = 4;
const LINES_EACH: usize = 2;

/// Paints from `top` and returns where the next part starts.
pub fn paint(fb: &mut PaintBuffer, listing: &Listing, (left, room): (u32, u32), top: i32) -> i32 {
    let Some(reviews) = &listing.known.reviews else { return top };
    let (r, m, s) = (roles(), metrics(), scale());
    let step = s.px(LINE) as i32;
    text::left(fb, left, top, HEADING, r.muted, m.small_px);
    let mut top = top + step;
    let lines = |fb: &mut PaintBuffer, said: &str, top: &mut i32, color, most: usize| {
        for (start, end) in text::wrap(said, room, m.small_px).into_iter().take(most) {
            text::left(fb, left, *top, said.get(start..end).unwrap_or(""), color, m.small_px);
            *top += step;
        }
    };
    let head = headline(reviews);
    lines(fb, as_str(&head), &mut top, r.text, LINES_EACH);
    for said in &reviews.newest {
        let line = said_line(said);
        lines(fb, as_str(&line), &mut top, r.text_2, LINES_EACH);
    }
    if reviews.others > 0 {
        lines(fb, SIGNED, &mut top, r.muted, LINES_EACH);
    }
    top + s.px(AFTER) as i32
}
