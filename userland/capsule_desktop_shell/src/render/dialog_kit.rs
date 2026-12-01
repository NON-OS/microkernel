// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What every shell dialog that is not the shared `Dialog` is drawn with,
//! so they all look alike: its colours from the theme's roles, its margin, a
//! filled and bordered panel, and a button whose keyboard focus wears a ring
//! in the accent. The lock screen, its passphrase prompt and the display
//! input menu use it.

use crate::render::fill::fill_rect;
use crate::render::layout::Rect;
use crate::render::measure_aa::measure_aa;
use crate::render::text_aa::text_aa;
use crate::render::ui_font;
use crate::render::ui_font::{top_y_centered, UI_PX};
use crate::state::Context;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

const MARGIN_LOGICAL: u32 = 20;

/// A dialog's colours, every one opaque, as `fill` writes them over what is
/// under it.
pub(super) struct Ink {
    pub(super) panel: u32,
    pub(super) border: u32,
    pub(super) fg: u32,
    pub(super) dim: u32,
    pub(super) warn: u32,
    /// A button that leaves things as they are, and its label.
    pub(super) quiet: (u32, u32),
    /// The button that acts, and its label.
    pub(super) act: (u32, u32),
}

pub(super) fn ink() -> Ink {
    let r = roles();
    Ink {
        panel: r.raised.argb(),
        border: r.border.argb(),
        fg: r.text.argb(),
        dim: r.muted.argb(),
        warn: r.warn.argb(),
        quiet: (r.inset.argb(), r.text.argb()),
        act: (r.accent.argb(), r.on_accent.argb()),
    }
}

pub(super) fn margin() -> u32 {
    ui_font::px(MARGIN_LOGICAL)
}

/// A dialog button in `bg` with its label in `fg`; the one the keyboard is
/// on (state::dialog_keys) wears a ring in the accent, so Enter's target is
/// never a guess.
pub(super) fn button(ctx: &Context, r: Rect, (bg, fg): (u32, u32), label: &str, focused: bool) {
    fill(ctx, r, bg);
    border(ctx, r, ink().border);
    if focused {
        let s = ui_font::scale();
        border(ctx, r, ctx.palette.accent);
        let inner = Rect {
            x: r.x + s,
            y: r.y + s,
            w: r.w.saturating_sub(2 * s),
            h: r.h.saturating_sub(2 * s),
        };
        border(ctx, inner, ctx.palette.accent);
    }
    let inner = r.w.saturating_sub(ui_font::px(8)) as i32;
    let fitted = text::clip_by(label, inner, |t| measure_aa(t, UI_PX) as i32);
    let tx = r.x + r.w.saturating_sub(measure_aa(fitted, UI_PX)) / 2;
    text_aa(ctx, tx, top_y_centered(r.y, r.h, UI_PX), fitted, fg, UI_PX);
}

pub(super) fn fill(ctx: &Context, r: Rect, argb: u32) {
    fill_rect((ctx.backing_va, ctx.stride, ctx.width, ctx.height), (r.x, r.y, r.w, r.h), argb);
}

pub(super) fn border(ctx: &Context, r: Rect, argb: u32) {
    let (va, st, w, h) = (ctx.backing_va, ctx.stride, ctx.width, ctx.height);
    let s = ui_font::scale();
    fill_rect((va, st, w, h), (r.x, r.y, r.w, s), argb);
    fill_rect((va, st, w, h), (r.x, r.y + r.h.saturating_sub(s), r.w, s), argb);
    fill_rect((va, st, w, h), (r.x, r.y, s, r.h), argb);
    fill_rect((va, st, w, h), (r.x + r.w.saturating_sub(s), r.y, s, r.h), argb);
}
