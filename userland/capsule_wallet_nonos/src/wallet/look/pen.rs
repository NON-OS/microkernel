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

//! Setting text of a kind at the display's scale times the chosen Text
//! size, so a larger Text size grows the words and the lines they sit on.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::ttf::text_scale::{scale as text_scale, ONE};
use nonos_toolkit::ttf::{draw_text_tracked, measure_tracked};

use super::face::font;
use super::kind::{spec, Kind, Spec};

/// Logical pixels of the design on this display.
pub fn px(v: u32) -> u32 {
    scale().px(v)
}

fn grow(v: f32) -> f32 {
    scale().font(v) * text_scale() as f32 / ONE as f32
}

/// The height of one line of `kind`.
pub fn line(kind: Kind) -> u32 {
    (grow(spec(kind).2) + 0.5) as u32
}

/// How wide `s` is set in `kind`.
pub fn width(kind: Kind, s: &str) -> u32 {
    let Spec(face, size, _, track, _) = spec(kind);
    let px = grow(size);
    font(face).map_or(0, |f| measure_tracked(f, s, px, px * track).max(0) as u32)
}

/// `s` in `kind` and `ink`, its line's top at `top`; the pen x after it.
pub fn text(fb: &mut PaintBuffer, x: u32, top: u32, kind: Kind, s: &str, ink: u32) -> u32 {
    let Spec(face, size, _, track, _) = spec(kind);
    let Some(f) = font(face) else { return x };
    let px = grow(size);
    let lead = line(kind).saturating_sub((px + 0.5) as u32) / 2;
    let (w, h, stride) = (fb.width, fb.height, fb.stride_words as usize);
    let y = top.saturating_add(lead) as i32;
    let end = draw_text_tracked(f, fb.pixels, stride, w, h, x as i32, y, s, ink, px, px * track);
    end.max(x as i32) as u32
}

/// `s` in its kind's own colour.
pub fn plain(fb: &mut PaintBuffer, x: u32, top: u32, kind: Kind, s: &str) -> u32 {
    text(fb, x, top, kind, s, spec(kind).4)
}

/// `s` with its right edge at `right`.
pub fn right(fb: &mut PaintBuffer, right: u32, top: u32, kind: Kind, s: &str, ink: u32) {
    let x = right.saturating_sub(width(kind, s));
    text(fb, x, top, kind, s, ink);
}

/// `s` broken into lines no wider than `w`, at word ends; the height used.
pub fn wrapped(
    fb: &mut PaintBuffer,
    x: u32,
    top: u32,
    w: u32,
    kind: Kind,
    s: &str,
    ink: u32,
) -> u32 {
    let mut y = top;
    let mut start = 0usize;
    let mut last_fit = 0usize;
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i <= bytes.len() {
        if i == bytes.len() || bytes[i] == b' ' {
            let piece = &s[start..i];
            if width(kind, piece) > w && last_fit > start {
                text(fb, x, y, kind, &s[start..last_fit], ink);
                y = y.saturating_add(line(kind));
                start = last_fit + 1;
            }
            last_fit = i;
        }
        i += 1;
    }
    if start < s.len() {
        text(fb, x, y, kind, &s[start..], ink);
        y = y.saturating_add(line(kind));
    }
    y - top
}
