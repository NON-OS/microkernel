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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use super::layout::{font, kv_adv, px, KV_PX};

// One label/value line in the info panel. The advance a column of them
// stacks by is the layout `kv_adv`, so no caller repeats the arithmetic.

/// Whether `value` takes the line under `label` in a width of `w`: it does
/// when it is wider than what the label leaves beside it, as at a large text
/// size, so the value is shown whole rather than cut.
pub fn kv_under(w: u32, label: &str, value: &str) -> bool {
    let kv_px = font(KV_PX);
    let room = w.saturating_sub(text::width(label, kv_px) + px(12));
    text::width(value, kv_px) > room
}

/// The advance of one label and value: one line, or two when the value
/// goes under its label.
pub fn kv_h(w: u32, label: &str, value: &str) -> u32 {
    kv_adv() * if kv_under(w, label, value) { 2 } else { 1 }
}

/// A label on the left and its value right-aligned on `x + w`, beside it, or
/// on the line under it when it is wider than the label leaves. Only a value
/// wider than the whole panel is cut. Returns its own advance.
pub fn kv(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, label: &str, value: &str) -> u32 {
    let (r, kv_px) = (roles(), font(KV_PX));
    let _ = fb.text_ttf(x as i32, y as i32, label, r.muted.argb(), kv_px);
    let under = kv_under(w, label, value);
    let (vy, room) = match under {
        true => (y + kv_adv(), w),
        false => (y, w.saturating_sub(text::width(label, kv_px) + px(12))),
    };
    let value = text::truncate(value, room, kv_px);
    text::right(fb, x + w, vy as i32, &value, r.text_2, kv_px);
    kv_adv() * if under { 2 } else { 1 }
}
