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

//! The frame of a review: the amount large, whether anything is signed,
//! and one row for each thing the signature covers or the payment costs,
//! in words a person checks before holding to sign.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{CYAN, ROW_LINE, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right};
use crate::wallet::look::shapes::{frame, rule};
use crate::wallet::send::hold::Hold;

/// One row: its name, its value, and whether the value is set in mono.
pub struct Row {
    pub name: &'static str,
    pub value: String,
    pub mono: bool,
}

/// The route and the network, the first row of every review, so it is in
/// sight before the hold at every Text size.
pub fn way(chain_id: u64, route: &str) -> Row {
    let value = format!("{route}, {}", crate::wallet::chain::named(chain_id));
    Row { name: "Leaves over", value, mono: false }
}

/// What anyone can see of the payment and what nobody can, two rows.
pub fn seen(anyone: &str, nobody: &str) -> [Row; 2] {
    let row = |name, value: &str| Row { name, value: String::from(value), mono: false };
    [row("Anyone can see", anyone), row("Stays hidden", nobody)]
}

/// What the review says of the signature while `hold` stands.
pub fn signed(hold: Hold) -> &'static str {
    if hold.holding() {
        "Keep holding to sign"
    } else {
        "Nothing is signed yet"
    }
}

/// Where the box goes: from `y` to no lower than `bottom`, `w` wide.
#[derive(Clone, Copy)]
pub struct Room {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub bottom: u32,
}

/// The box in `room`: `amount` and `status` over the rows, spaced as the
/// design spaces them where there is room and closer where there is not;
/// the y under it.
pub fn review_box(
    fb: &mut PaintBuffer,
    room: &Room,
    amount: &str,
    status: &str,
    rows: &[Row],
) -> u32 {
    let Room { x, y, w, bottom } = *room;
    let (pad, inner) = (px(32), w.saturating_sub(2 * px(32)));
    let mut ry = y + px(26);
    plain(fb, x + pad, ry, Kind::Amount, amount);
    let held = status != signed(Hold::default());
    let sy = ry + line(Kind::Amount).saturating_sub(line(Kind::Label)) / 2;
    right(fb, x + pad + inner, sy, Kind::Label, status, if held { CYAN } else { TEXT });
    ry += line(Kind::Amount) + px(14);
    let text_h = line(Kind::Row).max(line(Kind::RowMono));
    let left = bottom.saturating_sub(ry + px(14)) / (rows.len() as u32).max(1);
    let row_h = text_h + left.saturating_sub(text_h).clamp(px(2), px(14));
    for r in rows {
        let top = ry + (row_h - line(Kind::Row)) / 2;
        plain(fb, x + pad, top, Kind::Row, r.name);
        let kind = if r.mono { Kind::RowMono } else { Kind::Row };
        right(fb, x + pad + inner, top, kind, &r.value, TEXT);
        ry += row_h;
        rule(fb, x + pad, ry, inner, ROW_LINE);
    }
    let h = ry + px(14) - y;
    frame(fb, Rect::new(x, y, w, h), 2, TEXT);
    y + h
}
