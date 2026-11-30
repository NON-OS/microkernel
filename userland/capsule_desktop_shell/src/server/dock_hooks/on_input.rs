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

//! The dock and the Launchpad in the shell's input: the pointer at the foot,
//! the magnifier and the brand on the bar, a press on the dock, the wheel.

use crate::render::layout::{bottom_dock_rect, dock_area_rect};
use crate::render::topbar;
use crate::server::handlers::{launcher_focus, launchpad};
use crate::state::taskbar::{dock_pointer, reveal_taskbar};
use crate::state::Context;

/// The pointer, mirrored to the shell wherever it is: touching the bottom
/// edge brings the dock hidden by a full-screen window, and leaving its area
/// puts it away again (state/taskbar/dock_rule.rs).
pub fn hover(ctx: &mut Context, y: u32) {
    if ctx.height != 0 {
        let top = dock_area_rect(ctx.width, ctx.height).y;
        dock_pointer(&mut ctx.taskbar, y, ctx.height, top);
    }
}

/// The magnifier opens the Launchpad, as the Spotlight request does; the
/// brand brings up the dock, for a moment over a full-screen window.
pub fn bar_press(ctx: &mut Context, px: u32, py: u32) -> bool {
    if topbar::search_hit(ctx, px, py) {
        crate::server::handlers::spotlight_toggle::toggle(ctx);
        return true;
    }
    if topbar::brand_hit(px, py) {
        reveal_taskbar(&mut ctx.taskbar, crate::server::dock_clock::now());
        return true;
    }
    false
}

/// The dock brought up, for a moment over a full-screen window (View menu).
pub fn reveal(ctx: &mut Context) {
    reveal_taskbar(&mut ctx.taskbar, crate::server::dock_clock::now());
}

/// A press at the foot: near the hidden dock's edge it brings the dock
/// back, and on the shown dock it is the dock's.
pub fn foot_press(ctx: &mut Context, px: u32, py: u32) {
    if !ctx.taskbar.visible {
        if py >= bottom_dock_rect(ctx.width, ctx.height).y.saturating_sub(18) {
            reveal_taskbar(&mut ctx.taskbar, crate::server::dock_clock::now());
        }
        return;
    }
    launcher_focus::handle(ctx, px, py);
}

/// The wheel, which reaches the shell through the Launchpad's grab: its pages.
pub fn wheel(ctx: &mut Context, buf: &[u8]) {
    if ctx.launchpad_ui.launchpad {
        launchpad::wheel(ctx, crate::protocol::read_i32(buf, 28).unwrap_or(0));
    }
}
