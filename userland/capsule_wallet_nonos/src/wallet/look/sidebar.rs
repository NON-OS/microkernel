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

//! The left column: the wordmark, the switch between Private and Ethereum,
//! the places of the side on show, and the route, network and last read at
//! its foot. Each half of the switch and each place is a press.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::ink::{CYAN, DIM, GROUND, SIDE_LINE, TEXT};
use super::kind::Kind;
use super::pen::{line, plain, px, text, width};
use super::shapes::{fill, frame};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::state::side::{places, Place, Side};

/// The column's width in logical pixels, as the design sets it.
pub const WIDTH: u32 = 232;

/// The main area: right of the column, the whole height.
pub fn main_area(fb: &PaintBuffer) -> Rect {
    let x = px(WIDTH) + 1;
    Rect::new(x, 0, fb.width.saturating_sub(x), fb.height)
}

/// The column of `side`, `lit_now` lit, and its foot lines.
pub fn sidebar(
    fb: &mut PaintBuffer,
    side: Side,
    lit_now: Option<Place>,
    foot: &super::sidebar_foot::Foot,
) {
    fb.clear(GROUND);
    let edge = px(WIDTH);
    fb.fill_rect(edge, 0, nonos_toolkit::design::scale::scale().hair(), fb.height, SIDE_LINE);
    let left = px(32);
    let mut y = px(36);
    plain(fb, left, y, Kind::Mark, side.mark());
    y += line(Kind::Mark) + px(22);
    y = switch(fb, left, y, edge.saturating_sub(left + px(24)), side) + px(36);
    /* The route, network and block stay in sight at every Text size, so the
     * rows close up where the places would not fit above them. */
    let list = places(side);
    let room = super::sidebar_foot::top(fb).saturating_sub(y + px(16)) / list.len().max(1) as u32;
    let row_h = line(Kind::Nav).min(room);
    for (i, place) in list.iter().enumerate() {
        let name = place.name();
        let row = Rect::new(0, y, edge, row_h);
        if lit_now == Some(*place) {
            let bar = px(24).min(row.h);
            fill(fb, Rect::new(0, y + (row.h - bar) / 2, px(4), bar), CYAN);
            centred(fb, left, row, Kind::NavOn, name);
        } else {
            centred(fb, left, row, Kind::Nav, name);
        }
        hits::put(Press::Place(i as u8), row);
        y += row.h;
    }
    super::sidebar_foot::draw(fb, left, edge.saturating_sub(left + px(8)), foot);
}

/* A name in the middle of its row, also where its line is the taller. */
fn centred(fb: &mut PaintBuffer, x: u32, row: Rect, kind: Kind, name: &str) {
    plain(fb, x, (row.y + row.h / 2).saturating_sub(line(kind) / 2), kind, name);
}

/* The two halves, the side on show filled, side by side where both names
 * fit, else one over the other. Returns the y under it. */
fn switch(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, side: Side) -> u32 {
    let h = line(Kind::Switch) + px(16);
    let half = w / 2;
    let fits = width(Kind::Switch, Side::Ethereum.name()) + px(12) <= half;
    let (cw, rows) = if fits { (half, 1) } else { (half * 2, 2) };
    frame(fb, Rect::new(x, y, half * 2, h * rows), 1, SIDE_LINE);
    for s in [Side::Private, Side::Ethereum] {
        let i = s.index() as u32;
        let r =
            if fits { Rect::new(x + half * i, y, half, h) } else { Rect::new(x, y + h * i, cw, h) };
        let words = if s == side {
            fill(fb, r, TEXT);
            GROUND
        } else {
            DIM
        };
        let tx = r.x + r.w.saturating_sub(width(Kind::Switch, s.name())) / 2;
        text(fb, tx, r.y + px(8), Kind::Switch, s.name(), words);
        hits::put(Press::Side(s.index()), r);
    }
    y + h * rows
}
