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

//! The panel's presses: whether one lands on it, and the shell's own popup
//! window over its rectangle while it is up, so presses on it reach the
//! shell, which dismisses it.

use super::claim::{after_close, after_open};
use super::place::laid;
use crate::render::layout::Rect;
use crate::render::toast_view::hit;
use crate::state::{Context, TOAST_WINDOW_ID};
use crate::wm_client;

/// Whether a press at (`x`, `y`) lands on the toasts' panel.
pub fn toast_hit(ctx: &Context, x: u32, y: u32) -> bool {
    let (x, y) = (i32::try_from(x).unwrap_or(i32::MAX), i32::try_from(y).unwrap_or(i32::MAX));
    hit(&laid(ctx).1, x, y)
}

/// The panel is drawn in the chrome band, over every window; it is a window
/// of the shell's while it is up, so a press on it reaches the shell (which
/// dismisses it) instead of the window drawn under it. Reopened on every
/// change of its rect, since it is the bounds of the toasts' stack. The window
/// is counted closed or open only as the window manager answered (claim.rs),
/// so a call that failed is made again on the next sync.
pub(super) fn claim_presses(ctx: &mut Context, panel: Option<Rect>) {
    let want = panel.map(|p| (p.x, p.y, p.w, p.h));
    if want == ctx.toast_view.toast_window {
        return;
    }
    if ctx.toast_view.toast_window.is_some() {
        let rid = ctx.issue_request_id();
        let closed = wm_client::window_close(ctx.ports.wm_port, rid, TOAST_WINDOW_ID);
        ctx.toast_view.toast_window = after_close(ctx.toast_view.toast_window, closed);
        if ctx.toast_view.toast_window.is_some() {
            return;
        }
    }
    if let Some(p) = want {
        let rid = ctx.issue_request_id();
        let opened =
            wm_client::window_open(ctx.ports.wm_port, rid, TOAST_WINDOW_ID, WINDOW_KIND_POPUP, p);
        ctx.toast_view.toast_window = after_open(p, opened.is_ok());
    }
}

const WINDOW_KIND_POPUP: u32 = 3;
