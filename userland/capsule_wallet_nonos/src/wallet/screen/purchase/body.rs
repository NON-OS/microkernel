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

//! The content of a purchase past its consent, top to bottom: its lead, the
//! rows, then the form of a voucher channel.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::rows::rows;
use crate::wallet::etna::parts::fact::fact;
use crate::wallet::order::intake::Pending;
use crate::wallet::screen::page::lead;

/// Paint it in `c`; returns where the content ends.
pub fn paint(p: &Pending, fb: &mut PaintBuffer, c: Rect, s: &str) -> u32 {
    let mut y = lead(fb, c, s);
    for (label, value) in rows(p) {
        y += fact(fb, c.x, y, c.w, label, &value);
    }
    if super::form::open_form(p) {
        y += super::form::paint(p, fb, c, y);
    }
    y
}
