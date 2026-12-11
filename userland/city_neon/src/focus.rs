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

pub fn focus(out: &mut [u32], w: usize, h: usize) {
    let px: Vec<[u32; 3]> =
        out.iter().map(|&c| [(c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF]).collect();
    let mut soft = Layer::half(&px, w, h);
    soft.blur(1);
    soft.blur(1);
    let (mid, band) = (h / 2, h / SHARP);
    let mut row = Vec::new();
    for y in 0..h {
        let off = y.abs_diff(mid).saturating_sub(band);
        if off == 0 {
            continue;
        }
        let k = ((off * 256 / (mid - band).max(1)) as u32).min(256) * MOST / 256;
        // The row of the soft picture at once (Layer::row), each pixel as `at` reads it.
        soft.row(y, 2, w, &mut row);
        for x in 0..w {
            let i = y * w + x;
            out[i] = 0xFF00_0000 | mix(out[i] & 0x00FF_FFFF, row[x], k);
        }
    }
}
