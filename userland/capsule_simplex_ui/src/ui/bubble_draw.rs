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

//! Drawing a bubble on its side: ours on the right in the accent's tint,
//! theirs on the left on the pane's colour.

use nonos_app_skeleton::PaintBuffer;

use super::bubble::{width, Bubble};
use super::metrics::{body_px, small_px, Metrics, LINE, PAD, RADIUS, SMALL_LINE};
use super::theme::Colors;
use crate::proto::picture::Picture;

/// Draws `b` with its top at `y`, against the edge of the area `[x, x + w)`
/// its side belongs to.
pub fn draw(
    fb: &mut PaintBuffer,
    b: &Bubble,
    pic: Option<&Picture>,
    at: (u32, u32, u32),
    m: Metrics,
    c: &Colors,
) {
    let (x, w, y) = at;
    let pad = m.px(PAD);
    let bx = if b.sent { x + w - pad - b.w } else { x + pad };
    let fill = if b.sent { c.sent } else { c.pane };
    fb.fill_round(bx, y, b.w, b.h, m.px(RADIUS), fill);
    // A fill the ground has too (high contrast keeps both black) shows no
    // bubble: its edge does.
    if fill == c.ground {
        fb.stroke_round(bx, y, b.w, b.h, m.px(RADIUS), 1, c.rule);
    }
    let mut ty = y + pad;
    if !b.author.is_empty() {
        fb.text_ttf((bx + pad) as i32, ty as i32 - 2, &b.author, c.accent_text, small_px());
        ty += m.px(SMALL_LINE);
    }
    if let (Some((pw, ph)), Some(Picture::Shown { w, h, rgba })) = (b.pic, pic) {
        fb.blit_rgba8_scaled(bx + pad, ty, pw, ph, rgba, *w, *h);
        ty += ph + pad;
    }
    for line in &b.lines {
        fb.text_ttf((bx + pad) as i32, ty as i32, line, c.text, body_px());
        ty += m.px(LINE);
    }
    let meta_x = bx + b.w - pad - width(&b.meta, small_px());
    let tone = if b.failed { c.fail } else { c.muted };
    fb.text_ttf(meta_x as i32, ty as i32, &b.meta, tone, small_px());
}
