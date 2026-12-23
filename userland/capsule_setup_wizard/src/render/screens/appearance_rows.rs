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

/*
 * The Appearance step's list: every wallpaper by name, a tick beside each
 * one kept, and the desktop's named as such at the right edge. A canvas
 * with room for fewer rows shows a run of them round the highlighted one.
 */

use nonos_policy_proto::wallpaper_labels::WALLPAPER_LABELS;
use nonos_policy_proto::wallpapers_kept::kept;

use crate::render::canvas::Canvas;
use crate::render::theme::{ACCENT, ON_BAR};
use crate::render::widgets::rows::{Row, Rows};
use crate::render::widgets::{scroll, tick};
use crate::state::Context;

pub fn draw(cv: &mut Canvas, ctx: &Context) {
    let l = cv.l;
    let at = Rows { w: l.px(440), row_h: l.tight_h, indent: l.px(40), ..Rows::column(&l) };
    let sel = ctx.wall_sel as usize;
    let mut items = [Row::default(); WALLPAPER_LABELS.len()];
    for (i, item) in items.iter_mut().enumerate() {
        item.name = WALLPAPER_LABELS[i];
        item.shut = !kept(ctx.walls_kept, i as u8);
        item.value = if ctx.wall_desktop as usize == i { b"Desktop" } else { b"" };
    }
    let shown = scroll::draw(cv, &at, &items, sel, l.body_end - l.body_y);
    let side = l.px(24);
    for row in 0..shown.rows {
        let i = shown.first + row;
        if kept(ctx.walls_kept, i as u8) {
            let y = at.y + row as u32 * at.row_h + (at.row_h - side) / 2;
            tick::draw(cv, at.x, y, side, if i == sel { ON_BAR } else { ACCENT });
        }
    }
}
