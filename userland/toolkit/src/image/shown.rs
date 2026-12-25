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

//! A picture from outside, or a plain placeholder where it cannot be read.
//! Every decoder refuses a file it cannot read with a `DecodeError`; this is
//! what a capsule shows in that case, so a broken, truncated or hostile file
//! is a quiet grey box with a thin edge and never a panic or a half-drawn
//! picture over stale pixels.

use super::types::{DecodeError, ImageSize};
use super::{bmp, gif, jpeg, png};

/// The placeholder's inside.
pub const PLACEHOLDER_FILL: u32 = 0xFF2B_2E35;
/// Its one-pixel edge.
pub const PLACEHOLDER_EDGE: u32 = 0xFF50_5562;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Png,
    Gif,
    Bmp,
    Jpeg,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shown {
    /// The picture, decoded into the front of `out`, row after row.
    Picture(ImageSize),
    /// The file was refused for this reason; the box holds the placeholder.
    Placeholder(DecodeError),
}

/* Decode `input` into `out`. Refused, the w x h box at the front of `out`
 * (rows of `w`) is painted with the placeholder instead, over whatever the
 * decoder had written before it stopped. */
pub fn decode_or_placeholder(kind: Kind, input: &[u8], out: &mut [u32], w: u32, h: u32) -> Shown {
    let got = match kind {
        Kind::Png => png::decoder::decode_png_argb8888(input, out),
        Kind::Gif => gif::decode_gif_argb8888(input, out),
        Kind::Bmp => bmp::decode_bmp_argb8888(input, out),
        Kind::Jpeg => jpeg::decode_jpeg_argb8888(input, out),
    };
    match got {
        Ok(size) => Shown::Picture(size),
        Err(e) => {
            paint_placeholder(out, w, h);
            Shown::Placeholder(e)
        }
    }
}

/* The placeholder in a w x h box at the front of `out`, rows of `w`. A box
 * larger than `out` is painted as far as `out` reaches. */
pub fn paint_placeholder(out: &mut [u32], w: u32, h: u32) {
    let (w, h) = (w as usize, h as usize);
    if w == 0 {
        return;
    }
    for (y, row) in out.chunks_mut(w).take(h).enumerate() {
        for (x, px) in row.iter_mut().enumerate() {
            let edge = x == 0 || y == 0 || x + 1 == w || y + 1 == h;
            *px = if edge { PLACEHOLDER_EDGE } else { PLACEHOLDER_FILL };
        }
    }
}
