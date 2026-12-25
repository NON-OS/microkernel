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

//! A speaker for the master volume: a box and a cone, with no wave at level
//! 0, one up to half and two past it, and a cross in place of the waves,
//! dimmer, while it is muted. Where nothing can play (no sound device, or
//! one NØNOS cannot drive) the speaker is dimmer still and struck through.

use crate::render::surface::surface;
use crate::render::ui_font::glyph_scale as scale;
use crate::state::volume::{waves, Speaker};
use crate::state::Context;

pub(super) fn sound_glyph(ctx: &Context, x: u32, y: u32, speaker: Speaker) {
    let volume = match speaker {
        Speaker::Playing(volume) => volume,
        Speaker::Silent(_) => return silent(ctx, x, y),
    };
    let s = scale();
    let color = if volume.muted { ctx.palette.text_muted } else { ctx.palette.text_dim };
    body(ctx, x, y, color);
    let mut fb = surface(ctx);
    let (cx, cy) = ((x + 7 * s) as i32, (y + 6 * s) as i32);
    if volume.muted {
        let (l, r, t, b) =
            (cx + 3 * s as i32, cx + 7 * s as i32, cy - 2 * s as i32, cy + 2 * s as i32);
        for k in 0..s as i32 {
            fb.line(l, t + k, r, b + k, color);
            fb.line(l, b + k, r, t + k, color);
        }
        return;
    }
    for wave in 1..=waves(volume) {
        let r = (wave * 3 + 1) * s;
        arc(&mut fb, cx, cy, r as i32, s as i32, color);
    }
}

/// The box, 3 by 4, then the cone widening a row each way a column, over 4
/// columns, to the glyph's whole 12.
fn body(ctx: &Context, x: u32, y: u32, color: u32) {
    let s = scale();
    let mut fb = surface(ctx);
    fb.fill_rect(x + s, y + 4 * s, 3 * s, 4 * s, color);
    for c in 0..4 {
        let rise = 1 + c;
        fb.fill_rect(x + (4 + c) * s, y + (4 - rise) * s, s, (4 + 2 * rise) * s, color);
    }
}

/// Nothing can play: the speaker with no waves, struck through corner to
/// corner of the glyph.
fn silent(ctx: &Context, x: u32, y: u32) {
    let s = scale();
    let color = ctx.palette.text_muted;
    body(ctx, x, y, color);
    let mut fb = surface(ctx);
    let (l, r, t, b) = (x as i32, (x + 13 * s) as i32, y as i32, (y + 11 * s) as i32);
    for k in 0..s as i32 {
        fb.line(l + k, b, r + k, t, color);
    }
}

// The right-hand quarter of a circle, walked by y so its span stays whole.
fn arc(
    fb: &mut nonos_toolkit::paint::PaintBuffer<'_>,
    cx: i32,
    cy: i32,
    r: i32,
    t: i32,
    argb: u32,
) {
    let span = r * 7 / 10;
    for dy in -span..=span {
        let dx = isqrt((r * r - dy * dy) as u32) as i32;
        for k in 0..t.max(1) {
            let (px, py) = (cx + dx - k, cy + dy);
            if px >= 0 && py >= 0 {
                fb.blend_px(px as u32, py as u32, argb);
            }
        }
    }
}

fn isqrt(v: u32) -> u32 {
    let mut r = 0u32;
    while (r + 1) * (r + 1) <= v {
        r += 1;
    }
    r
}
