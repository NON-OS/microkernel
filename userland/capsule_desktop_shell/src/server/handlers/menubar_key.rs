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

//! The menu bar by keys alone. With no dock, Super+Space, which the router
//! hands the shell whatever has focus, opens the first title with its first
//! row ringed (and closes it again); the shell then holds the keys as it
//! does for any open menu. Left and Right go to the title beside, Up and
//! Down, Home and End move the ring over the live rows, and Enter or Space
//! does what the ringed row says.

use super::menubar_action::activate;
use crate::render::menubar_menu::{self, reach, row_step, title_step};
use crate::server::repaint::repaint_dropdown;
use crate::state::Context;
use nonos_app_skeleton::{KEY_DOWN, KEY_END, KEY_ENTER, KEY_HOME, KEY_LEFT, KEY_RIGHT, KEY_UP};
use nonos_toolkit::widgets::Pointer;

const KEY_SPACE: u32 = 0x20;

/// Open the first title by keys, or close the menu bar's drop-down if one
/// is open. With the dock, Super+Space is the Launchpad's.
#[cfg(not(feature = "desktop-dock"))]
pub fn toggle(ctx: &mut Context) {
    if ctx.menubar.open.is_some() || ctx.desk_ui.desktop_menu.is_some() {
        return super::menu_key::close_menus(ctx);
    }
    let was = reach(ctx);
    open_title(ctx, 0);
    repaint_dropdown(ctx, was);
}

fn open_title(ctx: &mut Context, title: usize) {
    ctx.menubar.open = Some(title);
    ctx.menubar.pointer = Pointer::new();
    ctx.menubar.key_row = row_step(ctx, title, None, 1);
}

/// A key while the menu bar's drop-down is open. Keys it has no use for are
/// swallowed, as they are by any open menu.
pub fn key(ctx: &mut Context, code: u32) {
    let Some(title) = ctx.menubar.open else { return };
    let was = reach(ctx);
    let row = ctx.menubar.key_row;
    match code {
        KEY_LEFT | KEY_RIGHT => {
            let step = if code == KEY_LEFT { -1 } else { 1 };
            open_title(ctx, title_step(ctx, title, step));
        }
        KEY_DOWN => ctx.menubar.key_row = row_step(ctx, title, row, 1),
        KEY_UP => ctx.menubar.key_row = row_step(ctx, title, row, -1),
        KEY_HOME => ctx.menubar.key_row = row_step(ctx, title, None, 1),
        KEY_END => ctx.menubar.key_row = row_step(ctx, title, None, -1),
        KEY_ENTER | KEY_SPACE => return choose(ctx, title, was),
        _ => return,
    }
    repaint_dropdown(ctx, was);
}

/* The ringed row's action, done once the drop-down is gone, as a click on
 * the row does it. With no row ringed the key does nothing. */
fn choose(ctx: &mut Context, title: usize, was: Option<nonos_toolkit::widgets::Rect>) {
    let Some(action) = ctx.menubar.key_row.and_then(|r| menubar_menu::action(ctx, title, r)) else {
        return;
    };
    ctx.menubar.open = None;
    ctx.menubar.key_row = None;
    ctx.menubar.pointer = Pointer::new();
    repaint_dropdown(ctx, was);
    activate(ctx, action);
}
