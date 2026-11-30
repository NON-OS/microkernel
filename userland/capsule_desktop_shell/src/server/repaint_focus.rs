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

//! The focused app changed: the menu bar names it, and with the dock so does
//! the dock's mark, so those are composed again and nothing between them.

#[cfg(feature = "desktop-dock")]
use super::repaint::dock_owed;
use super::repaint::{area, owed_parts, repaint, show_parts};
#[cfg(feature = "desktop-dock")]
use crate::render::layout::dock_area_rect;
use crate::render::menubar_rect;
#[cfg(feature = "desktop-dock")]
use crate::state::taskbar::focus_parts;
use crate::state::Context;

/// The focused app changed (the window manager's Focused notice): the menu
/// bar's first title and the dock's mark name it, so the bar and the dock's
/// area are composed again and nothing between them
/// (state/taskbar/focus_parts.rs). The whole chrome is drawn as ever; the
/// frame is presented with the bar named, and the dock's area is committed
/// after, from the frame now on screen, with the toasts' area when toasts
/// not yet drawn go on it. A frame the same as the one on screen is not
/// shown, and nothing is committed.
#[cfg(feature = "desktop-dock")]
pub fn repaint_focus(ctx: &mut Context) {
    let bar = area(menubar_rect(ctx.width));
    let dock = area(dock_area_rect(ctx.width, ctx.height));
    let menu_open = ctx.menubar.open.is_some();
    let whole_owed = dock_owed(ctx) || ctx.lock.screen.covers();
    let Some(strips) = focus_parts(bar, dock, whole_owed, menu_open) else {
        return repaint(ctx);
    };
    let Some(parts) = owed_parts(ctx, &strips, false) else {
        return repaint(ctx);
    };
    show_parts(ctx, parts);
    super::trusted_band::sync(ctx);
}

/// With no dock the bar alone names the app: it is composed again, unless a
/// drop-down is open, whose rows follow the focused app, or the whole frame
/// is owed.
#[cfg(not(feature = "desktop-dock"))]
pub fn repaint_focus(ctx: &mut Context) {
    if ctx.menubar.open.is_some() || ctx.lock.screen.covers() {
        return repaint(ctx);
    }
    let bar = area(menubar_rect(ctx.width));
    let Some(parts) = owed_parts(ctx, &[bar], false) else {
        return repaint(ctx);
    };
    show_parts(ctx, parts);
    super::trusted_band::sync(ctx);
}
