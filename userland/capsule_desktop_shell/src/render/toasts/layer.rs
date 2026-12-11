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

use super::paint::paint_toasts;
use super::place::{laid, toast_rect};
use super::press::claim_presses;
use crate::compositor_client::push_damage_commit;
use crate::render::toast_view::bounds;
use crate::render::Changed;
use crate::state::Context;

/// Bring the toasts' panel on screen in line with the queue: repaint the
/// chrome when the toasts changed since it was last painted, claim the
/// panel presses, and show its rectangle.
///
/// The panel used to be painted straight onto the chrome surface here,
/// after a transparent fill of its whole rectangle. That fill cut a hole in
/// whatever the chrome held there (the Launchpad, a menu, a dialog), and
/// every chrome paint in between, on each hover or icon drag step, cleared
/// the panel without drawing it again, so the toasts vanished until the
/// next clock tick. The panel is part of the frame of the chrome now
/// (`paint_in_chrome`), drawn over everything else in it.
pub fn sync_toast_layer(ctx: &mut Context) {
    ctx.toast_view.toasts_synced = ctx.toasts.generation();
    let live = !ctx.toasts.is_empty();
    if !live && !ctx.toast_view.toast_layer_live {
        return;
    }
    // The toasts change only their own rectangle, so the frame is shown
    // with only that composed again (render/chrome/show.rs), unless the
    // dock owes a show or hide or the lock screen is up.
    let r = toast_rect(ctx.width, ctx.height);
    if ctx.toast_view.toasts_drawn != ctx.toasts.generation() {
        let owed = crate::state::taskbar::dock_owed(&ctx.taskbar) || ctx.lock.screen.covers();
        let changed = match owed {
            true => Changed::Whole,
            false => Changed::Part(r.x, r.y, r.w, r.h),
        };
        crate::render::paint_chrome_in(ctx, changed);
    }
    ctx.toast_view.toast_layer_live = live;
    // Toasts not drawn take no presses, which belong to the prompt.
    let shown = !crate::server::trusted_band::wants_band(ctx);
    let panel = if shown { bounds(&laid(ctx).1) } else { None };
    claim_presses(ctx, panel);
    let rid = ctx.issue_request_id();
    let _ = push_damage_commit(ctx.ports.compositor_port, rid, r.x, r.y, r.w, r.h);
}

/// The toasts in the frame of the chrome, under every prompt; `shown` false
/// while the chrome is in the trusted band, when they are not drawn.
pub fn paint_in_chrome(ctx: &mut Context, shown: bool) {
    ctx.toast_view.toasts_drawn = ctx.toasts.generation();
    if shown && !ctx.toasts.is_empty() {
        paint_toasts(ctx);
    }
}
