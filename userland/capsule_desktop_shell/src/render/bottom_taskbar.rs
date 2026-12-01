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

//! The dock: a tile for each app, then the Launchpad slot.

use alloc::vec::Vec;

use super::dock_marks::{draw_divider, draw_launchpad_button, icon_size, running_dot};
use super::dock_view::{self, Tile};
use super::layout::{bottom_dock_rect, dock_box_inset, dock_pad, dock_stride, taskbar_entry_w};
use super::surface::surface;
use crate::state::apps::DOCK_APPS;
use crate::state::{Context, LAUNCHER_APPS, TASKBAR_NO_ACTIVE};
use nonos_toolkit::widgets::Rect;

/* An app's mark at the share of its tile the Launchpad's badges give it. */
const GLYPH_LOGICAL: u32 = 21;

/* The app tiles' boxes, which the paint, the light and the click all use. */
fn tile_boxes(width: u32, height: u32) -> Vec<Rect> {
    let dock = bottom_dock_rect(width, height);
    let (left, top) = (dock.x + dock_pad(), dock.y + dock_box_inset());
    let h = dock.h - 2 * dock_box_inset();
    dock_view::row(left, top, taskbar_entry_w(), h, dock_stride(), DOCK_APPS)
}

pub fn dock_tile_hit(width: u32, height: u32, x: u32, y: u32) -> Option<usize> {
    dock_view::hit(&tile_boxes(width, height), x as i32, y as i32)
}

pub fn dock_lit(ctx: &Context) -> (Option<usize>, Option<usize>) {
    dock_view::lit(&tile_boxes(ctx.width, ctx.height), &ctx.tile_pointer)
}

fn tile(ctx: &Context, index: usize) -> Tile {
    let t = &ctx.taskbar;
    let app = &LAUNCHER_APPS[index];
    Tile {
        icon: super::icons::icon_id(app.icon),
        open: t.open[index],
        active: t.active != TASKBAR_NO_ACTIVE && t.active as usize == index,
        pulsing: t.pulse_until_ms[index] > 0,
        off: crate::apps_off::is_off(app.service),
    }
}

pub fn paint_bottom_taskbar(ctx: &Context) {
    let boxes = tile_boxes(ctx.width, ctx.height);
    let tiles: Vec<Tile> = (0..boxes.len()).map(|i| tile(ctx, i)).collect();
    dock_view::draw(&mut surface(ctx), &tiles, &boxes, GLYPH_LOGICAL, &ctx.tile_pointer);
    for (t, at) in tiles.iter().zip(&boxes) {
        if t.open || t.active || t.pulsing {
            running_dot(ctx, at.x + at.w / 2, t.active);
        }
        if t.off {
            super::off_tile::marker(ctx, at.x, at.y, icon_size());
        }
    }
    let (box_top, box_h) = boxes.first().map_or((0, 0), |b| (b.y, b.h));
    draw_divider(ctx, box_top, box_h);
    draw_launchpad_button(ctx, box_top, box_h);
}
