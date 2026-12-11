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

/// A label on the left and its value right-aligned on `x + w`, the value cut to
/// whatever the label leaves behind. Returns its own advance.
pub fn kv(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, label: &str, value: &str) -> u32 {
    let (r, kv_px) = (roles(), font(KV_PX));
    let _ = fb.text_ttf(x as i32, y as i32, label, r.muted.argb(), kv_px);
    let room = w.saturating_sub(text::width(label, kv_px) + px(12));
    let value = text::truncate(value, room, kv_px);
    text::right(fb, x + w, y as i32, &value, r.text_2, kv_px);
    kv_adv()
}
