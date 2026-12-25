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

//! Draw each desktop entry: its mark, the centred name, and a dimmer line
//! naming what the entry is.

use super::cell_rect::cell_rect_in;
use super::grid::{room, GLYPH_GAP_LOGICAL};
use super::label::shown;
use super::meta::paint_meta;
use super::metrics::icon;
use super::rename::paint_rename;
use super::tile::scrim;
use crate::render::icons::draw_fs_icon;
use crate::render::measure_aa::measure_aa;
use crate::render::text_aa::text_aa;
use crate::render::ui_font::{line_h, px, LABEL_PX};
use crate::state::Context;

pub fn paint_desktop_icons(ctx: &Context) {
    let cell = super::grid::cell(ctx);
    for (i, item) in ctx.desktop_items.iter().enumerate() {
        let (cx, cy, cw, _) = cell_rect_in(ctx, cell, i);
        let label_y = cy + icon() + px(GLYPH_GAP_LOGICAL);
        let renaming = ctx.desk_ui.rename == Some(i);
        if !renaming {
            scrim(ctx, item, cx, cy, cw, label_y);
        }
        let icon_x = cx + (cw - icon()) / 2;
        draw_fs_icon(ctx, icon_x, cy, icon(), item.is_dir);
        if renaming {
            paint_rename(ctx, cx, cw, label_y);
        } else {
            let lines = paint_label(ctx, &item.name, cx, cw, label_y);
            paint_meta(ctx, item, cx, cw, label_y + lines * line_h(LABEL_PX));
        }
    }
}

/// The icon being dragged, under the cursor. It is drawn with the chrome, so
/// it stays in sight over any window it is dragged across.
pub fn paint_drag_ghost(ctx: &Context) {
    if ctx.desk_ui.drag_moved {
        if let Some(item) = ctx.desk_ui.drag_from.and_then(|i| ctx.desktop_items.get(i)) {
            let gx = ctx.desk_ui.drag_x.saturating_sub(icon() / 2);
            let gy = ctx.desk_ui.drag_y.saturating_sub(icon() / 2);
            draw_fs_icon(ctx, gx, gy, icon(), item.is_dir);
        }
    }
}

// The name, centred in the cell.
/// The name's lines, each centred in the cell; how many.
fn paint_label(ctx: &Context, name: &str, cx: u32, cw: u32, label_y: u32) -> u32 {
    let lines = shown(name, room(cw));
    for (i, line) in lines.iter().enumerate() {
        let x = cx + cw.saturating_sub(measure_aa(line, LABEL_PX)) / 2;
        let y = label_y + i as u32 * line_h(LABEL_PX);
        text_aa(ctx, x, y, line, ctx.palette.text, LABEL_PX);
    }
    lines.len().max(1) as u32
}
