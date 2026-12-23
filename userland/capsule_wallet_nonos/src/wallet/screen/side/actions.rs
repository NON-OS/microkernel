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

//! The row at the foot of a screen of either side: its buttons from the
//! left, and the keys that work there at the right.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::DIM;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, px, text, width};
use crate::wallet::look::shapes::{button, button_h, Style};
use crate::wallet::screen::hits::{self, Press};

/// The row's top in the main area `c`.
pub fn top(c: Rect) -> u32 {
    c.y + c.h.saturating_sub(button_h())
}

/// Each button with its style and press, a press taken only when it is not
/// off; then `keys` as key and what it does, right-aligned.
pub fn actions(
    fb: &mut PaintBuffer,
    c: Rect,
    buttons: &[(&str, Style, Press)],
    keys: &[(&str, &str)],
) {
    let y = top(c);
    crate::wallet::look::scroll::close(fb, y.saturating_sub(px(12)));
    let mut x = c.x;
    for (label, style, press) in buttons {
        let r = button(fb, x, y, label, *style);
        if *style != Style::Off {
            hits::put(*press, r);
        }
        x += r.w + px(12);
    }
    let ty = y + (button_h() - line(Kind::Hint)) / 2;
    let mut right = c.x + c.w;
    for (key, does) in keys.iter().rev() {
        right -= width(Kind::Hint, does);
        text(fb, right, ty, Kind::Hint, does, DIM);
        right -= px(7) + width(Kind::HintKey, key);
        text(fb, right, ty, Kind::HintKey, key, crate::wallet::look::ink::TEXT);
        right -= px(22);
    }
}
