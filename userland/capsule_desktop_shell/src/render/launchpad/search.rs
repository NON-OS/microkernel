// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Launchpad search pill: a rounded field that filters the grid as you type.

use super::grid::{search_h, search_w, search_y};
use crate::render::measure_aa::measure_aa;
use crate::render::palette;
use crate::render::panel::panel;
use crate::render::text_aa::text_aa;
use crate::render::ui_font::{px, top_y_centered, UI_PX};
use crate::state::Context;
use nonos_toolkit::widgets::{text, Rect};

const PLACEHOLDER: &str = "Search applications...";

pub(super) fn rect(ctx: &Context) -> (u32, u32, u32, u32) {
    let w = search_w().min(ctx.width);
    let x = (ctx.width.saturating_sub(w)) / 2;
    (x, search_y(), w, search_h())
}

/// Whether a point falls inside the search pill, so a click there is absorbed
/// by the field rather than dismissing the overlay.
pub(crate) fn hit(ctx: &Context, px: u32, py: u32) -> bool {
    let (x, y, w, h) = rect(ctx);
    px >= x && px < x + w && py >= y && py < y + h
}

pub(super) fn paint(ctx: &Context) {
    let (x, y, w, h) = rect(ctx);
    let p = ctx.palette;
    let border = if ctx.launchpad_ui.launchpad_query.is_empty() { p.line_soft } else { p.accent };
    panel(ctx, Rect { x, y, w, h }, palette::R_DOCK, p.tile_fill, border);

    let pad = px(14);
    let text_x = x + pad;
    let avail = w.saturating_sub(2 * pad);
    let top_y = top_y_centered(y, h, UI_PX);

    if ctx.launchpad_ui.launchpad_query.is_empty() {
        let s = text::clip_by(PLACEHOLDER, avail as i32, query_w);
        text_aa(ctx, text_x, top_y, s, p.text_dim, UI_PX);
    } else {
        let s = text::clip_by(&ctx.launchpad_ui.launchpad_query, avail as i32, query_w);
        text_aa(ctx, text_x, top_y, s, p.text, UI_PX);
        let caret_x = text_x + measure_aa(s, UI_PX) + px(2);
        text_aa(ctx, caret_x, top_y, "_", p.accent, UI_PX);
    }
}

fn query_w(text: &str) -> i32 {
    measure_aa(text, UI_PX) as i32
}
