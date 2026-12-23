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

//! Text in the weights these screens use.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::font::ttf::{builtin_face, draw_text_with, line_height, measure_with};
use nonos_toolkit::theme::{roles, Opaque};
use nonos_toolkit::widgets::text::{left, truncate_by, wrap, wrap_by};

use super::sizes::Sizes;

/// A title in the medium weight; returns the height it took. A name longer
/// than a line is cut, never drawn over the edge.
pub fn title(
    fb: &mut PaintBuffer,
    (x, y, w): (u32, i32, u32),
    text: &str,
    ink: Opaque,
    px: f32,
) -> u32 {
    let step = line_height(px).max(1) as u32;
    let lines = title_lines(text, w, px);
    let size = text_scale::apply(px);
    let Some(face) = builtin_face(false, true) else { return 0 };
    let (stride, bw, bh) = (fb.stride_words as usize, fb.width, fb.height);
    for (i, &(a, b)) in lines.iter().enumerate() {
        let top = y + (i as u32 * step) as i32;
        let words = truncate_by(&text[a..b], w as i32, |t| measure_with(face, t, size));
        draw_text_with(face, fb.pixels, stride, bw, bh, x as i32, top, &words, ink.argb(), size);
    }
    lines.len() as u32 * step
}

fn title_lines(text: &str, w: u32, px: f32) -> alloc::vec::Vec<(usize, usize)> {
    let size = text_scale::apply(px);
    let Some(face) = builtin_face(false, true) else { return alloc::vec::Vec::new() };
    wrap_by(text, w as i32, |t| measure_with(face, t, size))
}

pub fn title_height(text: &str, w: u32, px: f32) -> u32 {
    title_lines(text, w, px).len() as u32 * line_height(px).max(1) as u32
}

/// The first of `sizes` a title fits on one line at, or the last of them.
pub fn fitting(text: &str, w: u32, px: f32) -> f32 {
    let steps = [px, px * 0.9, px * 0.8];
    steps.into_iter().find(|&s| title_lines(text, w, s).len() <= 1).unwrap_or(steps[2])
}

/// Whether a line at `y` stands whole in the buffer. A line that does not is
/// left out: half a line of text only looks broken.
pub fn whole(fb: &PaintBuffer, y: i32, h: u32) -> bool {
    y >= 0 && y as u32 + h <= fb.height
}

/// Sentences, wrapped; returns the height they took.
pub fn prose(
    fb: &mut PaintBuffer,
    (x, y, w): (u32, i32, u32),
    text: &str,
    ink: Opaque,
    (px, step): (f32, u32),
) -> u32 {
    let lines = wrap(text, w, px);
    for (i, &(a, b)) in lines.iter().enumerate() {
        let y = y + (i as u32 * step) as i32;
        if whole(fb, y, step) {
            left(fb, x, y, &text[a..b], ink, px);
        }
    }
    lines.len() as u32 * step
}

pub fn prose_height(text: &str, w: u32, (px, step): (f32, u32)) -> u32 {
    wrap(text, w, px).len() as u32 * step
}

/// A filled box whose top may lie above the buffer.
pub fn fill(fb: &mut PaintBuffer, (x, y): (u32, i32), (w, h): (u32, u32), ink: Opaque) {
    let bottom = y + h as i32;
    if bottom <= 0 {
        return;
    }
    let top = y.max(0);
    fb.fill_rect(x, top as u32, w, (bottom - top) as u32, ink.argb());
}

/// A thin line `w` wide between two lines of a list, ending at `y`.
pub fn hairline(fb: &mut PaintBuffer, y: i32, w: u32, s: &Sizes) {
    let y = y - s.hair as i32;
    if whole(fb, y, s.hair) {
        fb.fill_rect(s.pad, y as u32, w, s.hair, roles().border.argb());
    }
}
