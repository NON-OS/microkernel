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
//! The pointer over the dock's tiles and the Launchpad's page tabs. Each
//! change redraws only when it changes what is lit: the Launchpad through
//! the input repaint, the dock through its own refresh.

#[cfg(feature = "desktop-dock")]
use crate::render::dock_lit;
#[cfg(feature = "desktop-dock")]
use crate::render::launchpad::tabs_lit;
#[cfg(feature = "desktop-dock")]
use crate::server::refresh_taskbar::refresh_taskbar;
use crate::state::Context;

type Lit = ((Option<usize>, Option<usize>), Option<usize>);

#[cfg(feature = "desktop-dock")]
fn lit(ctx: &Context) -> Lit {
    (dock_lit(ctx), if ctx.launchpad_ui.launchpad { tabs_lit(ctx) } else { None })
}

#[cfg(feature = "desktop-dock")]
fn redraw(ctx: &mut Context, was: Lit) {
    let now = lit(ctx);
    if now.1 != was.1 {
        super::repaint::repaint(ctx);
    } else if now.0 != was.0 && ctx.taskbar.visible {
        refresh_taskbar(ctx);
    }
}

#[cfg(not(feature = "desktop-dock"))]
fn lit(_ctx: &Context) -> Lit {
    Lit::default()
}

#[cfg(not(feature = "desktop-dock"))]
fn redraw(_ctx: &mut Context, _was: Lit) {}

pub fn moved(ctx: &mut Context, x: i32, y: i32) {
    let was = lit(ctx);
    ctx.tile_pointer.moved(x, y);
    redraw(ctx, was);
}

#[cfg(feature = "desktop-dock")]
pub fn pressed(ctx: &mut Context, x: i32, y: i32, touch: bool) {
    if !ctx.taskbar.visible {
        return;
    }
    if touch {
        ctx.tile_pointer.touched(x, y);
    } else {
        ctx.tile_pointer.pressed(x, y);
    }
}

#[cfg(not(feature = "desktop-dock"))]
pub fn pressed(_ctx: &mut Context, _x: i32, _y: i32, _touch: bool) {}

pub fn released(ctx: &mut Context) {
    let was = lit(ctx);
    ctx.tile_pointer.released();
    redraw(ctx, was);
}
