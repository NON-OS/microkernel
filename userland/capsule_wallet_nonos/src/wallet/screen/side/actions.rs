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
//! left, and the keys that work there at the right. In a window too narrow
//! for every button on one row, as half a screen is, the buttons take more
//! rows upward from the foot, and the keys are shown only where they stand
//! clear of the last button.

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::button_flow::{buttons as set, rows, step};
use crate::wallet::look::ink::DIM;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, px, text, width};
use crate::wallet::look::shapes::{button_h, Style};
use crate::wallet::screen::hits::Press;

/// The row's top in the main area `c`.
pub fn top(c: Rect) -> u32 {
    c.y + c.h.saturating_sub(button_h())
}

/// The width `keys` take on the row, key and what it does, each apart.
pub fn keys_w(keys: &[(&str, &str)]) -> u32 {
    let one =
        |(key, does): &(&str, &str)| width(Kind::HintKey, key) + px(7) + width(Kind::Hint, does);
    let all: u32 = keys.iter().map(one).sum();
    all + px(22) * (keys.len() as u32).saturating_sub(1)
}

/// Each button with its style and press, a press taken only when it is not
/// off; then `keys` as key and what it does, right-aligned, where they stand
/// clear of the last button.
pub fn actions(
    fb: &mut PaintBuffer,
    c: Rect,
    buttons: &[(&str, Style, Press)],
    keys: &[(&str, &str)],
) {
    actions_noted(fb, c, None, buttons, keys);
}

/// The same, with an amber notice held in the foot right above the buttons,
/// as they are held: never scrolled away while they are on show. The first
/// button, where it goes on, does so only while each notice of the screen
/// is in sight whole; a plain one, which leaves, always works.
pub fn actions_noted(
    fb: &mut PaintBuffer,
    c: Rect,
    note: Option<(&str, &str)>,
    buttons: &[(&str, Style, Press)],
    keys: &[(&str, &str)],
) {
    let labels: Vec<&str> = buttons.iter().map(|(l, _, _)| *l).collect();
    let more = rows(&labels, c.w).saturating_sub(1) * step();
    let first = top(c).saturating_sub(more);
    let held = note.map_or(0, |(_, body)| super::notice::notice_h(c.w, body) + px(12));
    let note_top = first.saturating_sub(held);
    crate::wallet::look::scroll::close(fb, note_top.saturating_sub(px(12)));
    if let Some((head, body)) = note {
        super::notice::notice(fb, c.x, note_top, c.w, head, body);
    }
    let whole = crate::wallet::look::scroll::notices_whole();
    let off =
        |i: usize, s: Style| if i == 0 && !whole && s != Style::Plain { Style::Off } else { s };
    let buttons: Vec<_> =
        buttons.iter().enumerate().map(|(i, &(l, s, p))| (l, off(i, s), p)).collect();
    let buttons = buttons.as_slice();
    let (y, end) =
        if buttons.is_empty() { (top(c), c.x) } else { set(fb, (c.x, first, c.w), buttons) };
    if end + px(22) + keys_w(keys) > c.x + c.w {
        return;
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
