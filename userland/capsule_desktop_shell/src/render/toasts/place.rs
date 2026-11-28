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

//! Where the toasts go: each toast's box, stacked up from above the dock at
//! the right with the first up at the top, and the area the whole stack can
//! reach, which a frame that changes the toasts composes again.

use alloc::vec::Vec;

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::{SPACE, TOAST_W};
use nonos_toolkit::widgets::Toast;

use crate::render::layout::{bottom_dock_rect, Rect};
use crate::render::toast_view::stack;
use crate::render::ui_font::{px, valid_str};
use crate::state::toasts::MAX_TOASTS;
use crate::state::Context;

const TOAST_RIGHT_INSET_LOGICAL: u32 = 12;
const TOAST_DOCK_GAP_LOGICAL: u32 = 10;

/// Words enough to fill every line a toast may take, so its height is the
/// tallest a toast can be.
const FULL: &str = "m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m \
m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m m";

fn foot(display_width: u32, display_height: u32) -> u32 {
    let dock = bottom_dock_rect(display_width, display_height);
    dock.y.saturating_sub(px(TOAST_DOCK_GAP_LOGICAL))
}

fn room(display_width: u32) -> u32 {
    display_width.saturating_sub(px(TOAST_RIGHT_INSET_LOGICAL) * 2)
}

/// Every pixel the stack can cover: as wide as the widest toast and as tall
/// as a full queue of the tallest, ending above the dock at the right.
pub fn toast_rect(display_width: u32, display_height: u32) -> Rect {
    let w = scale().px(TOAST_W).min(room(display_width));
    let tallest = Toast::new(FULL).size().1;
    let gap = scale().px(u32::from(SPACE.xs));
    let h = MAX_TOASTS as u32 * (tallest + gap);
    let x = display_width.saturating_sub(w + px(TOAST_RIGHT_INSET_LOGICAL));
    let bottom = foot(display_width, display_height);
    let y = bottom.saturating_sub(h);
    Rect { x, y, w, h: bottom - y }
}

/// Each toast up, in its tone, and the box it is drawn in.
pub(super) fn laid(ctx: &Context) -> (Vec<Toast<'_>>, Vec<Rect>) {
    let toasts: Vec<Toast<'_>> = ctx
        .toasts
        .iter_live()
        .map(|t| Toast::new(valid_str(&t.text[..t.len])).tone(t.level.tone()))
        .collect();
    let right = ctx.width.saturating_sub(px(TOAST_RIGHT_INSET_LOGICAL));
    let boxes = stack(&toasts, right, foot(ctx.width, ctx.height), room(ctx.width));
    (toasts, boxes)
}
