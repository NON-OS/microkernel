// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A dialog's text: one line cut to its width with an ellipsis, and where
//! a paragraph wraps, at a space when there is one in reach.

use crate::render::measure_aa::measure_aa;
use crate::render::text_aa::text_aa;
use crate::state::Context;
use nonos_toolkit::widgets::text;

const ELLIPSIS: &str = "...";

pub(super) fn line(ctx: &Context, x: u32, top_y: u32, text: &str, argb: u32, px: f32, max_w: u32) {
    let fitted = fit(text, px, max_w);
    if fitted.len() == text.len() {
        text_aa(ctx, x, top_y, text, argb, px);
        return;
    }
    nonos_toolkit::text::watch::cut(nonos_toolkit::text::watch::Kind::Ellipsis, text);
    let room = max_w.saturating_sub(measure_aa(ELLIPSIS, px));
    let cut = fit(text, px, room);
    // text_aa answers where the pen stopped, not how far it went: the
    // ellipsis goes there, after the words, not that far again to the right.
    let end = text_aa(ctx, x, top_y, cut, argb, px);
    text_aa(ctx, end, top_y, ELLIPSIS, argb, px);
}

pub(super) fn wrap_at(text: &str, px: f32, max_w: u32) -> usize {
    let fitted = fit(text, px, max_w);
    if fitted.len() == text.len() {
        return text.len();
    }
    match fitted.rfind(' ') {
        Some(i) if i > 0 => i,
        _ if !fitted.is_empty() => {
            nonos_toolkit::text::watch::cut(nonos_toolkit::text::watch::Kind::Broken, text);
            fitted.len()
        }
        _ => text.char_indices().nth(1).map_or(text.len(), |(i, _)| i),
    }
}

/// The longest start of `s` that fits `max_w` at `px`, measured as it is drawn.
fn fit(s: &str, px: f32, max_w: u32) -> &str {
    text::clip_by(s, max_w as i32, |t| measure_aa(t, px) as i32)
}
