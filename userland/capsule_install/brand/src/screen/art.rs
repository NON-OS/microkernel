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

//! The picture behind every screen, made once at start: decoded, cut to the
//! shape of the canvas, and shaded where text goes, so a key press only
//! copies it.

use nonos_toolkit::image::jpeg::decode_jpeg_argb8888;

use super::layout::{layout, Layout};
use super::theme::BACKDROP;

/// Pixels `bake` needs to decode the picture into.
pub const WORK: usize = 1920 * 1080;

/// How much of the picture shows, of 256: under text, where it has all but
/// come out of the shade beside it, and clear of both.
const UNDER_TEXT: u32 = 11;
const NEARLY: u32 = 205;
const CLEAR: u32 = 256;

/// Fill `out`, `w` by `h` pixels in rows of `spx`, with the picture in `jpeg`,
/// shaded; false, and `out` not to be shown, when the picture does not decode.
pub fn bake(
    jpeg: &[u8],
    out: &mut [u32],
    spx: usize,
    (w, h): (u32, u32),
    work: &mut [u32],
) -> bool {
    let Ok(size) = decode_jpeg_argb8888(jpeg, work) else { return false };
    let (sw, sh) = (size.width, size.height);
    if w == 0 || h == 0 || sw < 2 || sh < 2 || spx < w as usize {
        return false;
    }
    // Picture pixels to a canvas pixel, in 65536ths, so the canvas is covered.
    let step = ((u64::from(sw) << 16) / u64::from(w)).min((u64::from(sh) << 16) / u64::from(h));
    let start = |from: u32, to: u32| ((u64::from(from) << 16) - step * u64::from(to)) / 2;
    let (x0, y0) = (start(sw, w), start(sh, h));
    let l = layout(w, h);
    for (y, row) in out.chunks_mut(spx).take(h as usize).enumerate() {
        let sy = y0 + step * y as u64;
        let below = under(&l, y as u32);
        for (x, p) in row.iter_mut().take(w as usize).enumerate() {
            let keep = beside(&l, x as u32) * below / 256;
            *p = blend(BACKDROP, sample(work, (sw, sh), x0 + step * x as u64, sy), keep);
        }
    }
    true
}

/// How much shows at `x`: next to nothing as far as the column reaches,
/// then more and more, in the places kernel setup has it.
fn beside(l: &Layout, x: u32) -> u32 {
    let (text, nearly, clear) = (l.col_x + l.col_w + l.reach, l.px(1478), l.px(1670));
    let part = |from: u32, to: u32| x.saturating_sub(from).min(to - from) * 256 / (to - from);
    UNDER_TEXT
        + (NEARLY - UNDER_TEXT) * part(text, nearly) / 256
        + (CLEAR - NEARLY) * part(nearly, clear) / 256
}

/// How much of that shows at `y`: the keys and the release stand on shade.
fn under(l: &Layout, y: u32) -> u32 {
    let up = l.height.saturating_sub(y);
    ramp(up, l.height.saturating_sub(l.body_end), l.height.saturating_sub(l.body_end) + l.px(150))
}

/// `UNDER_TEXT` up to `from`, `CLEAR` past `to`, easing between them.
fn ramp(at: u32, from: u32, to: u32) -> u32 {
    let t = at.saturating_sub(from).min(to - from) * 256 / (to - from).max(1);
    let eased = (t * t * (768 - 2 * t)) >> 16;
    UNDER_TEXT + (CLEAR - UNDER_TEXT) * eased / 256
}

/// The picture at (x, y) in 65536ths of a pixel, between its four nearest.
fn sample(px: &[u32], (w, h): (u32, u32), x: u64, y: u64) -> u32 {
    let (ix, iy) = (((x >> 16) as u32).min(w - 2), ((y >> 16) as u32).min(h - 2));
    let (fx, fy) = ((x >> 8) as u32 & 0xFF, (y >> 8) as u32 & 0xFF);
    let at =
        |dx: u32, dy: u32| px.get(((iy + dy) * w + ix + dx) as usize).copied().unwrap_or(BACKDROP);
    blend(blend(at(0, 0), at(1, 0), fx), blend(at(0, 1), at(1, 1), fx), fy)
}

/// `b` over `a` at `t` of 256, two channels at a time.
fn blend(a: u32, b: u32, t: u32) -> u32 {
    let mix = |a: u32, b: u32| ((a * (256 - t) + b * t) >> 8) & 0x00FF_00FF;
    0xFF00_0000 | mix(a & 0x00FF_00FF, b & 0x00FF_00FF) | (mix(a >> 8 & 0xFF, b >> 8 & 0xFF) << 8)
}

/// The ground of one frame: the shaded picture, or a plain one without it.
/// `calm` darkens all of it, for a screen that uses the whole width.
pub fn ground(out: &mut [u32], art: Option<&[u32]>, calm: bool) {
    match art.filter(|art| art.len() == out.len()) {
        Some(art) if calm => {
            for (p, &a) in out.iter_mut().zip(art) {
                *p = 0xFF00_0000 | ((a >> 2 & 0x003F_3F3F) + 0x0005_0607);
            }
        }
        Some(art) => out.copy_from_slice(art),
        None => out.fill(BACKDROP),
    }
}
