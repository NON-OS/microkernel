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

//! The dock in the shell's loop: its window told apart from an app's, the
//! full-screen windows it hides under, its sync after each batch, and its
//! pulses and brand reveal run out on the tick.

use crate::server::refresh_taskbar::refresh_taskbar;
use crate::state::chrome::TASKBAR_WINDOW_ID;
use crate::state::taskbar::{expire_taskbar_pulses, expire_taskbar_visibility, set_full_screen};
use crate::state::{Context, TaskbarState, Uptime};

/// The dock's own window, which the window manager's notices also name.
pub fn is_dock_window(window_id: u32) -> bool {
    window_id == TASKBAR_WINDOW_ID
}

/// A window covering the dock's band shown or gone: the dock hides under it.
pub fn full_screen(state: &mut TaskbarState, pid: u32, window_id: u32, on: bool) {
    set_full_screen(state, pid, window_id, on);
}

/// The dock drawn or cleared, its window opened or closed, as its rule says.
pub fn sync(ctx: &mut Context) {
    crate::server::dock_sync::sync(ctx);
}

/// The dock's pulses and its brand reveal run out, then the sync.
pub fn expire(ctx: &mut Context, now: Uptime) {
    let pulse_dirty = expire_taskbar_pulses(&mut ctx.taskbar, now);
    expire_taskbar_visibility(&mut ctx.taskbar, now);
    if pulse_dirty && ctx.taskbar.visible {
        refresh_taskbar(ctx);
    }
    sync(ctx);
}
