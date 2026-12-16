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
//! Focus: the picture sharp through its middle and softening toward its
//! top and bottom edges, as a lens close to a model city does, so the eye
//! rests where the detail is and the city reads as a whole beyond it.

use alloc::vec::Vec;

use super::bloom::Layer;
use super::palette::mix;

/// The sharp band half height and the most the edges soften, of 256.
const SHARP: usize = 4;
const MOST: u32 = 200;

/// The softened picture the edges blend toward: `px` halved and blurred.
pub fn soft(out: &[u32], w: usize, h: usize) -> Layer {
    let px: Vec<[u32; 3]> =
        out.iter().map(|&c| [(c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF]).collect();
    let mut soft = Layer::half(&px, w, h);
    soft.blur(1);
    soft.blur(1);
    soft
}

/// How far row `y` of `h` blends toward the soft picture, of 256, or None
/// in the sharp band.
pub fn weight(y: usize, h: usize) -> Option<u32> {
    let (mid, band) = (h / 2, h / SHARP);
    let off = y.abs_diff(mid).saturating_sub(band);
    (off > 0).then(|| ((off * 256 / (mid - band).max(1)) as u32).min(256) * MOST / 256)
}

/// Which rows of `soft` a frame `h` high reads: those the rows off the
/// sharp band blend from (Layer::sources). The relight makes the soft
/// picture again only there; no row reads the rest.
pub fn read_rows(soft: &Layer, h: usize) -> Vec<bool> {
    let mut read = alloc::vec![false; soft.h];
    for (a, b) in (0..h).filter(|&y| weight(y, h).is_some()).map(|y| soft.sources(y, 2)) {
        (read[a], read[b]) = (true, true);
    }
    read
}

/// Row `y` of `out` blended `k` toward `soft`, read as `Layer::row` reads it.
pub fn blend_row(
    out: &mut [u32],
    soft: &Layer,
    (w, y): (usize, usize),
    k: u32,
    row: &mut Vec<u32>,
) {
    soft.row(y, 2, w, row);
    for (o, &r) in out[y * w..(y + 1) * w].iter_mut().zip(&row[..w]) {
        *o = 0xFF00_0000 | mix(*o & 0x00FF_FFFF, r, k);
    }
}

pub fn focus(out: &mut [u32], w: usize, h: usize) {
    let soft = soft(out, w, h);
    let mut row = Vec::new();
    for y in 0..h {
        if let Some(k) = weight(y, h) {
            blend_row(out, &soft, (w, y), k, &mut row);
        }
    }
}
