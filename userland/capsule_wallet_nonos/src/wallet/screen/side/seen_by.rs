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

//! What anyone can see of a private payment and what stays hidden, in two
//! columns, drawn only where the screen has room for them above `bottom`.

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::look::ink::{SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::rule;

const SEEN: &str = "This 0x account sent a pool transfer and paid its fee. Every private \
    payment sent from here leaves from this account, so they can be linked to each other.";
const HIDDEN: &str = "Who was paid, and how much.";

pub fn seen_by(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, bottom: u32) {
    let col = w.saturating_sub(px(48)) / 2;
    let need = line(Kind::Label) + px(22) + 3 * line(Kind::Body);
    if y + need > bottom {
        return;
    }
    for (i, (head, body)) in [("Anyone can see", SEEN), ("Stays hidden", HIDDEN)].iter().enumerate()
    {
        let cx = x + (col + px(48)) * i as u32;
        plain(fb, cx, y, Kind::Label, head);
        let ry = y + line(Kind::Label) + px(10);
        rule(fb, cx, ry, col, TEXT);
        wrapped(fb, cx, ry + px(12), col, Kind::Body, body, SOFT);
    }
}
