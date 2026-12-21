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
//! The ink of the duration beside a command block.
//! Every line box of the page on show, in the run style the model gave it,
//! with the rules a table row draws (canvas).

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::{ascent_with, builtin_face, draw_text_sheared, OBLIQUE};

use super::super::sheet_scale::on_screen;
use super::super::state::State;
use super::super::table_paint::paint_row;
use super::super::theme;
use super::page_index;
use crate::doc::align::line_offset;
use crate::doc::style::Family;
use crate::doc::table::syntax::is_row;

pub(super) fn paint_lines(state: &State, fb: &mut PaintBuffer, sx: u32, sy: u32) {
    let Some(page) = state.pages.get(page_index(state)) else { return };
    let m = on_screen(state.page_metrics.margin) as i32;
    let (w, h, stride) = (fb.width, fb.height, fb.stride_words as usize);
    let cw = state.page_metrics.content_width();
    let th = theme::active();
    for (li, line) in page.lines.iter().enumerate() {
        let Some(b) = state.doc.blocks.get(line.block) else { continue };
        if is_row(b.as_str()) {
            let tail = li + 1 == page.lines.len();
            paint_row(state, fb, line, (sx as i32 + m, sy as i32 + m), tail);
            continue;
        }
        let Some(text) = b.as_str().get(line.start..line.end) else { continue };
        let st = b.style_at(line.start);
        let Some(f) = builtin_face(st.family == Family::Mono, st.bold) else { continue };
        let x = sx as i32 + m + on_screen(line_offset(b, line, cw)) as i32;
        let y = sy as i32 + m + on_screen(line.y) as i32;
        let px = on_screen(st.size_px);
        let slant = if st.italic { OBLIQUE } else { 0.0 };
        let ink = th.ink(st.color);
        let end = draw_text_sheared(f, fb.pixels, stride, w, h, x, y, text, ink, px, 0.0, slant);
        if st.underline || st.strike {
            let a = ascent_with(f, px);
            if st.underline {
                rule(fb, x, y + a + scale().px(2) as i32, end - x, px, ink);
            }
            if st.strike {
                rule(fb, x, y + a * 2 / 3, end - x, px, ink);
            }
        }
    }
}

// A horizontal rule under or through a run, drawn at the run's own colour and
// scaled with its size so underline and strike stay legible at every zoom.
fn rule(fb: &mut PaintBuffer, x: i32, y: i32, len: i32, px: f32, color: u32) {
    if len <= 0 || x < 0 || y < 0 {
        return;
    }
    let t = ((px / 14.0) as u32).max(1);
    fb.blend_rect(x as u32, y as u32, len as u32, t, color);
}
