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

//! A notice with an amber bar at its left: what a person must know before
//! they rely on the screen, such as words LONEWOLF does not restore.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{AMBER, SOFT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, px, text, wrapped, wrapped_h};
use crate::wallet::look::shapes::fill;

/// The notice from `y`, `w` wide; the y under it.
pub fn notice(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, head: &str, body: &str) -> u32 {
    let inner = x + px(24);
    let iw = w.saturating_sub(px(24));
    text(fb, inner, y, Kind::Label, head, AMBER);
    let used =
        line(Kind::Label) + wrapped(fb, inner, y + line(Kind::Label), iw, Kind::Body, body, SOFT);
    fill(fb, Rect::new(x, y, px(5), used), AMBER);
    crate::wallet::look::scroll::notice(Rect::new(x, y, w, used), fb.height);
    y + used
}

/// How tall the notice of `body` is, `w` wide.
pub fn notice_h(w: u32, body: &str) -> u32 {
    line(Kind::Label) + wrapped_h(w.saturating_sub(px(24)), Kind::Body, body)
}
