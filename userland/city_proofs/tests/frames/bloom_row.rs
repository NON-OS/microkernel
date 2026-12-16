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
//! The neon light pass reads its halos a row at a time (city_neon
//! bloom::Layer::row); every pixel of a row is the same as the pixel read
//! alone (Layer::at), at both scales the light pass reads, so the frame is
//! unchanged by the faster read.

use city_neon::bloom::{reads, Layer};

fn layer(w: usize, h: usize, seed: u32) -> Layer {
    let mut s = seed;
    let px = (0..w * h)
        .map(|_| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            [s >> 24, (s >> 16) & 0xFF, (s >> 8) & 0xFF]
        })
        .collect();
    Layer { w, h, px }
}

#[test]
fn a_row_read_at_once_is_every_pixel_read_alone() {
    for (lw, lh, scale) in [(320, 180, 2), (160, 90, 4), (7, 3, 2), (1, 1, 4)] {
        let l = layer(lw, lh, (lw * 31 + lh) as u32);
        let (w, h) = (lw * scale, lh * scale);
        let mut row = Vec::new();
        for y in 0..h {
            l.row(y, scale, w, &mut row);
            for (x, &px) in row.iter().enumerate().take(w) {
                assert_eq!(px, l.at(x, y, scale), "{lw}x{lh} at {scale}x: ({x}, {y})");
            }
        }
    }
}

/// A span of a row (Layer::row_span), the light pass way of reading only
/// where pixels are lit again, is those columns of the whole row.
#[test]
fn a_span_of_a_row_is_those_columns_of_the_row() {
    for (lw, lh, scale) in [(320, 180, 2), (160, 90, 4), (7, 3, 2), (1, 1, 4)] {
        let l = layer(lw, lh, (lw * 17 + lh) as u32);
        let (w, h) = (lw * scale, lh * scale);
        let (mut row, mut span) = (Vec::new(), Vec::new());
        for y in (0..h).step_by(3) {
            l.row(y, scale, w, &mut row);
            for (x0, x1) in [(0, w), (0, 1), (w - 1, w), (w / 3, w / 2 + 1), (5.min(w - 1), w)] {
                l.row_span(y, scale, (x0, x1), &mut span);
                assert_eq!(span[..], row[x0..x1], "{lw}x{lh} at {scale}x: row {y}, {x0}..{x1}");
            }
        }
    }
}

/// The frame columns that read a layer column (bloom::reads), which the
/// relight marks to light again when that column changed, are exactly those
/// whose read (Layer::row) takes it: none missed, so the relit frame is the
/// frame lit whole, and none more, so no pixel is lit again for nothing.
#[test]
fn the_columns_that_read_a_layer_column_are_exactly_its_readers() {
    for (lw, scale) in [(320usize, 2usize), (160, 4), (7, 2), (5, 4), (1, 2), (1, 4)] {
        for n in (lw * scale).saturating_sub(scale - 1).max(1)..=lw * scale {
            let read = |x: usize| {
                let c0 = ((x * 16 / scale).saturating_sub(8) / 16).min(lw - 1);
                [c0, (c0 + 1).min(lw - 1)]
            };
            for l in 0..lw {
                let want: Vec<usize> = (0..n).filter(|&x| read(x).contains(&l)).collect();
                let (x0, x1) = reads(l, lw, scale, n);
                assert_eq!(
                    (x0..x1).collect::<Vec<_>>(),
                    want,
                    "column {l} of {lw} at {scale}x over {n}"
                );
            }
        }
    }
}
