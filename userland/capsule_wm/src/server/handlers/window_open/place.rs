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

//! Place a newly opened window.
//!
//! In a set place, never a free spot. A window whose client draws at the
//! rect it is given (TAKES_HALF) opens on a free half of the screen
//! (open_rule.rs): the right first, then the left. Any other normal window,
//! and one with every half taken, opens centred at its own size, the first
//! slot of the cascade (cascade.rs). Nothing already showing moves.
//!
//! Non-normal windows (dialogs, tooltips) keep their requested position.

use crate::geometry::{clamp_to_display, Rect};
use crate::state::Context;
use crate::window::table::MAX_WINDOWS;
use crate::window::{Kind, Visibility};

use super::super::shell_pid::shell_pid;
use super::cascade::cascade;
use super::constants::scale_rule::quarters_for;
use super::constants::{band_for, menubar_for};
use super::halves::Area;
use super::open_rule::free_half;

pub(super) fn place(ctx: &Context, kind: Kind, requested: Rect, halves: bool) -> Rect {
    let requested = clamp_to_display(requested, ctx.display_width, ctx.display_height);
    if kind != Kind::Normal {
        return requested;
    }
    let (w, h) = (ctx.display_width, ctx.display_height);
    let band = band_for(ctx.bottom_band.logical_for(shell_pid()), w, h);
    if halves {
        let mut showing = [(0, 0, 0, 0); MAX_WINDOWS];
        let mut n = 0;
        for s in ctx
            .windows
            .windows()
            .filter(|s| s.kind == Kind::Normal && s.visibility == Visibility::Visible)
        {
            showing[n] = (s.rect.x, s.rect.y, s.rect.width, s.rect.height);
            n += 1;
        }
        let bar = menubar_for(w, h);
        let work: Area = (0, bar, w, h.saturating_sub(bar + band));
        if let Some((x, y, width, height)) = free_half(&[work], quarters_for(w, h), &showing[..n]) {
            return Rect { x, y, width, height };
        }
    }
    cascade(w, h, band, 0, requested)
}
