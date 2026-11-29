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

//! A press on the desktop itself: the magnifier and brand on the menu bar,
//! an icon (the start of a drag), the hidden dock's edge, and otherwise the
//! window under the press.

use crate::render::desktop_icons;
use crate::server::{desktop, dock_hooks};
use crate::state::Context;

pub(super) fn desk(ctx: &mut Context, x: i32, y: i32, touch: bool) -> bool {
    let (px, py) = (x as u32, y as u32);
    // The magnifier and the brand on the menu bar, with the dock.
    if dock_hooks::bar_press(ctx, px, py) {
        return true;
    }
    // A left-press on an icon begins a potential drag. If the pointer never
    // moves, release opens it; if it moves onto a folder, release moves it
    // there. Both resolve in drop_drag. The pointer is grabbed for the whole
    // gesture so the release reaches the shell even over another window.
    if let Some(idx) = desktop_icons::hit(ctx, px, py) {
        ctx.desk_ui.drag_from = Some(idx);
        ctx.desk_ui.drag_moved = false;
        ctx.desk_ui.drag_x = px;
        ctx.desk_ui.drag_y = py;
        desktop::grab_drag(ctx);
        return true;
    }
    super::super::tile_hover::pressed(ctx, x, y, touch);
    dock_hooks::foot_press(ctx, px, py);
    true
}
