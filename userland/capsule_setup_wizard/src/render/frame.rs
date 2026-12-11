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

//! The frame of a setup screen: the brand panel, then in the column beside it the
//! step marker, the title, the line under it, and the keys under a full rule,
//! each where the layout of the canvas puts it.

use crate::render::ink::{draw_label, draw_text, draw_title};

use crate::render::canvas::Canvas;
use crate::render::chrome;
use crate::render::layout::{layout, Layout};
use crate::render::paint::fill_rect;
use crate::render::theme::{self, BACKDROP, FG, HINT};
use crate::state::Context;

/// Where a screen is drawn: the off-screen frame show.rs puts on the
/// surface, or the surface itself when none could be mapped.
pub fn buffer(ctx: &Context) -> &'static mut [u32] {
    let spx = ctx.stride as usize / 4;
    let at = if ctx.back != 0 { ctx.back } else { ctx.base };
    // SAFETY: `base` and `back` are private mappings setup made at start,
    // each `stride * height` bytes with the product checked (setup/run.rs),
    // so either holds `spx * height` pixels; `back` is 0 when it could not
    // be mapped, and `base` is drawn on instead. Only this process writes
    // either; the compositor reads `base` through its own view.
    unsafe { core::slice::from_raw_parts_mut(at as *mut u32, spx * ctx.height as usize) }
}

/// The layout of the canvas of this setup.
pub fn layout_of(ctx: &Context) -> Layout {
    layout(ctx.width, ctx.height)
}

/// The canvas of this setup, over the buffer above.
pub fn canvas(ctx: &Context) -> Canvas<'static> {
    let spx = ctx.stride as usize / 4;
    Canvas { buf: buffer(ctx), spx, w: ctx.width, h: ctx.height }
}

pub fn frame(ctx: &Context, title: &[u8], sub: &[u8], footer: &[u8]) {
    let w = ctx.width;
    let l = layout_of(ctx);
    let cv = &mut canvas(ctx);
    for p in cv.buf.iter_mut() {
        *p = BACKDROP;
    }
    chrome::panel(cv.buf, cv.spx, &l, ctx.step);
    chrome::phase_marker(cv.buf, cv.spx, &l, ctx.step);
    let x = l.col_x;
    draw_title(cv, x, l.title_y, title, FG, l.title_px);
    draw_text(cv, x, l.sub_y, sub, theme::SUB);
    let hair = l.scale.px(1).max(1);
    fill_rect(cv, l.panel_w + 1, l.foot_y, w, hair, theme::RULE);
    if let Some(keys) = footer.strip_suffix(b"ESC BACK").filter(|_| ctx.navigation.editing()) {
        draw_label(cv, x, l.keys_y, &[keys, b"ESC REVIEW"].concat(), HINT);
    } else {
        draw_label(cv, x, l.keys_y, footer, HINT);
    }
}
