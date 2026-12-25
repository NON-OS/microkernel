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

//! Redraw the chrome and immediately present it. Input handlers must use this
//! rather than calling paint alone: painting only updates the backing buffer,
//! so without the damage commit the compositor never shows the change until the
//! next clock tick, which leaves menus half-drawn or ghosted behind the cursor.
//! A frame the compositor took was damaged by the request that took it, so
//! only what that request did not damage is committed (render/chrome/sent.rs);
//! committed after it, the same part, or the whole screen, was composed a
//! second time.

use crate::compositor_client::push_damage_commit;
use crate::render::layout::Rect;
use crate::render::toasts::place::toast_rect;
use crate::render::{menubar_menu, menubar_rect, paint_chrome, paint_chrome_parts, Changed};
use crate::state::taskbar::{
    dock_owed as owed_by_dock, dropdown_parts, part_frame, settle_drawn, Area, Parts,
};
use crate::state::Context;

pub use super::repaint_focus::repaint_focus;

pub fn repaint(ctx: &mut Context) {
    let whole = (0, 0, ctx.width, ctx.height);
    for &(x, y, w, h) in paint_chrome(ctx).owed().of(&[whole]) {
        let rid = ctx.issue_request_id();
        let _ = push_damage_commit(ctx.ports.compositor_port, rid, x, y, w, h);
    }
    settle_drawn(&mut ctx.taskbar);
    super::trusted_band::sync(ctx);
}

/// The same, for a change that stays inside `r` (the row lit in an open
/// menu): the whole chrome is drawn, and only `r` is composed again
/// (render/chrome/show.rs), with the toasts' area when toasts not yet drawn
/// go on this frame. A dock shown or hidden, or the lock screen, is shown
/// whole.
pub fn repaint_part(ctx: &mut Context, r: Rect) {
    let Some(parts) = owed_parts(ctx, &[area(r)], dock_owed(ctx)) else {
        return repaint(ctx);
    };
    show_parts(ctx, parts);
    super::trusted_band::sync(ctx);
}

/// An Alt+Tab press moved the strip on: the strip where it was, `was`, and
/// where it is now, both with their shadow (render/switch strip_area). With
/// no strip up before or after, the whole chrome.
pub fn repaint_strip(ctx: &mut Context, was: Option<Rect>) {
    let now = crate::render::switch::strip_area(ctx);
    let r = match (was, now) {
        (Some(a), Some(b)) => {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            let x1 = (a.x + a.w).max(b.x + b.w);
            let y1 = (a.y + a.h).max(b.y + b.h);
            Rect { x, y, w: x1 - x, h: y1 - y }
        }
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => return repaint(ctx),
    };
    repaint_part(ctx, r);
}

/// A change of the menu bar's drop-down (opened, closed, or gone to another
/// title): the bar and the drop-down where it was, `was`, its reach before
/// the change, and where it is now (state/taskbar/dropdown_parts.rs), with
/// the toasts' area when toasts not yet drawn go on this frame. A dock shown
/// or hidden, the lock screen, or more parts than a frame names, is shown
/// whole.
pub fn repaint_dropdown(ctx: &mut Context, was: Option<Rect>) {
    let bar = area(menubar_rect(ctx.width));
    let now = menubar_menu::reach(ctx).map(area);
    let (parts, n) = dropdown_parts(bar, was.map(area), now);
    let Some(parts) = owed_parts(ctx, &parts[..n], dock_owed(ctx)) else {
        return repaint(ctx);
    };
    show_parts(ctx, parts);
    super::trusted_band::sync(ctx);
}

/// The bar's tooltip shown, taken away or gone to the other icon: the bar
/// and the tooltip where it was, `was`, and where it is now
/// (render/topbar/tip.rs), in the parts a drop-down's change takes.
pub fn repaint_tip(ctx: &mut Context, was: Option<Rect>) {
    let bar = area(menubar_rect(ctx.width));
    let now = crate::render::topbar::tip_rect(ctx).map(area);
    let (parts, n) = dropdown_parts(bar, was.map(area), now);
    let Some(parts) = owed_parts(ctx, &parts[..n], dock_owed(ctx)) else {
        return repaint(ctx);
    };
    show_parts(ctx, parts);
    super::trusted_band::sync(ctx);
}

/// `changed` and what else this frame owes the screen in part
/// (state/taskbar/part_frame.rs); None when it is owed whole. `dock_owed`:
/// the dock shown or hidden since it was drawn, and this frame not the
/// dock's own.
pub(super) fn owed_parts(ctx: &Context, changed: &[Area], dock_owed: bool) -> Option<Parts> {
    let new_toasts = ctx.toast_view.toasts_drawn != ctx.toasts.generation();
    let toasts = new_toasts.then(|| area(toast_rect(ctx.main().0, ctx.main().1)));
    part_frame(changed, toasts, dock_owed, ctx.lock.screen.covers())
}

/// The frame drawn and presented with its first part named, and the parts
/// that present did not damage committed after it: the rest when it was
/// presented, none when it was submitted whole or was the same as the one on
/// screen, every one when the compositor took neither.
pub(super) fn show_parts(ctx: &mut Context, parts: Parts) {
    let (x, y, w, h) = parts.first();
    let painted = paint_chrome_parts(ctx, Changed::Part(x, y, w, h), parts.as_slice());
    for &(x, y, w, h) in painted.owed().of(parts.as_slice()) {
        let rid = ctx.issue_request_id();
        let _ = push_damage_commit(ctx.ports.compositor_port, rid, x, y, w, h);
    }
}

pub(super) fn dock_owed(ctx: &Context) -> bool {
    owed_by_dock(&ctx.taskbar)
}

pub(super) fn area(r: Rect) -> Area {
    (r.x, r.y, r.w, r.h)
}
