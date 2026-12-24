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

//! A passphrase field: a box with a dot for each character typed, never
//! the characters, or a hint while it is empty.

use super::super::dialog_kit::{border, fill};
use super::super::dialog_text::line;
use crate::render::measure_aa::measure_aa;
use crate::render::ui_font::{px, top_y_centered, UI_PX};
use crate::state::Context;
use nonos_toolkit::theme::roles;

/// The room for a hint inside a field: its width less the padding each side.
fn room(r: (u32, u32, u32, u32)) -> u32 {
    r.2.saturating_sub(2 * px(14))
}

/// Whether `hint` reads whole inside the field `r`.
pub(super) fn holds(r: (u32, u32, u32, u32), hint: &str) -> bool {
    measure_aa(hint, UI_PX) <= room(r)
}

pub(super) fn paint(ctx: &Context, r: (u32, u32, u32, u32), chars: usize, hint: &str, live: bool) {
    let (b, k) = (super::rect(r), roles());
    fill(ctx, b, k.sunken.argb());
    border(ctx, b, if live { ctx.palette.accent } else { k.border_strong.argb() });
    let pad = px(14);
    if chars == 0 {
        let y = top_y_centered(b.y, b.h, UI_PX);
        line(ctx, b.x + pad, y, hint, k.quiet.argb(), UI_PX, room(r));
        return;
    }
    let (d, step) = (px(8), px(14));
    let room = (b.w.saturating_sub(2 * pad) / step) as usize;
    let y = b.y + b.h.saturating_sub(d) / 2;
    for i in 0..chars.min(room) {
        let x = b.x + pad + i as u32 * step;
        fill(ctx, crate::render::layout::Rect { x, y, w: d, h: d }, k.text.argb());
    }
}
