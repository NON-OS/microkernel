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

//! The wolf of the Private side, drawn in its characters and their tones.
//! It is a picture, so the Text size does not grow it; the display does.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::ttf::{draw_text_tracked, measure_tracked};

use super::face::{font, Face};
use super::ink::{CYAN, PAPER, SMOKE, WOLF};
use super::wolf_art::{KIND, WOLF as ROWS};

/// The tone of a KIND character, or None for nothing.
pub fn tone(kind: u8) -> Option<u32> {
    match kind {
        b'1' => Some(WOLF),
        b'2' => Some(PAPER),
        b'3' => Some(CYAN),
        b'4' => Some(SMOKE),
        _ => None,
    }
}

/// The columns and rows of the picture.
pub fn cells() -> (u32, u32) {
    let cols = ROWS.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    (cols as u32, ROWS.len() as u32)
}

/// The width and height of the picture set at `size` logical pixels, one
/// row every `step`.
pub fn extent(size: f32, step: f32) -> (u32, u32) {
    let (cols, rows) = cells();
    let px = scale().font(size);
    let advance = font(Face::Mono).map_or(0, |f| measure_tracked(f, "M", px, 0.0).max(0) as u32);
    (cols * advance, (scale().font(step) * rows as f32) as u32)
}

/// The size and row step, in logical pixels, of the largest picture that
/// fits `w` by `h` device pixels, at the design's 18.8 to 14.8 proportion.
pub fn fit(w: u32, h: u32) -> (f32, f32) {
    let (wide, tall) = extent(10.0, 10.0 * RATIO);
    let k = (w as f32 / wide.max(1) as f32).min(h as f32 / tall.max(1) as f32);
    (10.0 * k, 10.0 * k * RATIO)
}

const RATIO: f32 = 18.8 / 14.8;

/// The picture with its top left at `x`, `y`: runs of one tone as one
/// string, so a row is a handful of draws.
pub fn wolf(fb: &mut PaintBuffer, x: u32, y: u32, size: f32, step: f32) {
    let Some(f) = font(Face::Mono) else { return };
    let px = scale().font(size);
    let advance = measure_tracked(f, "M", px, 0.0).max(0) as u32;
    let (w, h, stride) = (fb.width, fb.height, fb.stride_words as usize);
    for (row, (art, kind)) in ROWS.iter().zip(KIND.iter()).enumerate() {
        let top = y + (scale().font(step) * row as f32) as u32;
        let (art, kind) = (art.as_bytes(), kind.as_bytes());
        let mut start = 0;
        while start < art.len() {
            let k = kind.get(start).copied().unwrap_or(b'0');
            let mut end = start + 1;
            while end < art.len() && kind.get(end).copied().unwrap_or(b'0') == k {
                end += 1;
            }
            if let (Some(ink), Ok(run)) = (tone(k), core::str::from_utf8(&art[start..end])) {
                let at = (x + advance * start as u32) as i32;
                draw_text_tracked(f, fb.pixels, stride, w, h, at, top as i32, run, ink, px, 0.0);
            }
            start = end;
        }
    }
}
