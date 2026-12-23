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

/// `v` at the display's scale and, but for the wordmark, which is drawn as
/// a sign at one size, the Text size.
fn grow(kind: Kind, v: f32) -> f32 {
    let text = if kind == Kind::Mark { ONE } else { text_scale() };
    scale().font(v) * text as f32 / ONE as f32
}

/// The height of one line of `kind`.
pub fn line(kind: Kind) -> u32 {
    (grow(kind, spec(kind).2) + 0.5) as u32
}

/// How wide `s` is set in `kind`.
pub fn width(kind: Kind, s: &str) -> u32 {
    let Spec(face, size, _, track, _) = spec(kind);
    let px = grow(kind, size);
    font(face).map_or(0, |f| measure_tracked(f, s, px, px * track).max(0) as u32)
}

/// `s` in `kind` and `ink`, its line's top at `top`; the pen x after it.
pub fn text(fb: &mut PaintBuffer, x: u32, top: u32, kind: Kind, s: &str, ink: u32) -> u32 {
    let Spec(face, size, _, track, _) = spec(kind);
    let Some(f) = font(face) else { return x };
    let px = grow(kind, size);
    let lead = line(kind).saturating_sub((px + 0.5) as u32) / 2;
    let (w, h, stride) = (fb.width, fb.height, fb.stride_words as usize);
    super::scroll::note(top.saturating_add(line(kind)));
    let y = top.saturating_add(lead) as i32 - super::scroll::shift() as i32;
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

/// The lines of `s` no wider than `w`, broken at word ends.
fn lines(w: u32, kind: Kind, s: &str) -> alloc::vec::Vec<&str> {
    let mut out = alloc::vec::Vec::new();
    let (mut start, mut last_fit) = (0usize, 0usize);
    let bytes = s.as_bytes();
    for i in 0..=bytes.len() {
        if i == bytes.len() || bytes[i] == b' ' {
            if width(kind, &s[start..i]) > w && last_fit > start {
                out.push(&s[start..last_fit]);
                start = last_fit + 1;
            }
            last_fit = i;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// The pieces of `s` no wider than `w`, broken at word ends and inside a
/// word that is wider than a line, so no letter of it is left out.
pub fn broken(w: u32, kind: Kind, s: &str) -> alloc::vec::Vec<alloc::string::String> {
    let mut out = alloc::vec::Vec::new();
    for piece in lines(w, kind, s) {
        let mut now = alloc::string::String::new();
        for c in piece.chars() {
            now.push(c);
            if width(kind, &now) > w && now.chars().count() > 1 {
                now.pop();
                out.push(core::mem::take(&mut now));
                now.push(c);
            }
        }
        out.push(now);
    }
    out
}

/// How tall `s` is broken into lines no wider than `w`.
pub fn wrapped_h(w: u32, kind: Kind, s: &str) -> u32 {
    lines(w, kind, s).len() as u32 * line(kind)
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
    for piece in lines(w, kind, s) {
        text(fb, x, y, kind, piece, ink);
        y = y.saturating_add(line(kind));
    }
    y - top
}
