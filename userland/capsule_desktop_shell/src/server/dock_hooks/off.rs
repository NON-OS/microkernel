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

//! With no dock: no window of its own to tell apart, nothing to hide under a
//! full-screen window, nothing to sync or run out, and no foot press, hover
//! or wheel of its or the Launchpad's. The brand on the bar brings the
//! Terminal forward instead (server/terminal_reach.rs).

use crate::state::{Context, TaskbarState, Uptime};

pub fn is_dock_window(_window_id: u32) -> bool {
    false
}

pub fn full_screen(_state: &mut TaskbarState, _pid: u32, _window_id: u32, _on: bool) {}

pub fn sync(_ctx: &mut Context) {}

pub fn expire(_ctx: &mut Context, _now: Uptime) {}

pub fn hover(_ctx: &mut Context, _y: u32) {}

/// The brand brings the Terminal forward, there being no dock to bring up.
pub fn bar_press(ctx: &mut Context, px: u32, py: u32) -> bool {
    crate::server::terminal_reach::brand_press(ctx, px, py)
}

pub fn foot_press(_ctx: &mut Context, _px: u32, _py: u32) {}

pub fn wheel(_ctx: &mut Context, _buf: &[u8]) {}
