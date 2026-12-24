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
//! A halved and blurred layer made again only in the tiles a change can
//! reach (city_neon layer_part.rs) is the layer made whole: over random
//! pictures of odd and even sizes, with random pixels changed, at the
//! bloom and the radii of the focus, every layer pixel the same, and every
//! pixel that moved reported; tiles side by side are made as one box.

use city_neon::bloom::Layer;
use city_neon::layer_part::{redo, tiles, TALL};

fn made(src: &[[u32; 3]], (w, h): (usize, usize), radii: &[usize]) -> Layer {
    let mut l = Layer::half(src, w, h);
    radii.iter().for_each(|&r| l.blur(r));
    l
}

#[test]
fn a_layer_made_again_by_tiles_is_the_layer_made_whole() {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut below = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    for (w, h, radii) in [
        (96, 54, &[2usize, 2][..]),
        (51, 37, &[3, 3][..]),
        (130, 70, &[1, 1][..]),
        (9, 7, &[2, 2][..]),
    ] {
        for round in 0..16 {
            let mut src: Vec<[u32; 3]> = (0..w * h)
                .map(|_| [below(256) as u32, below(256) as u32, below(256) as u32])
                .collect();
            let mut kept = made(&src, (w, h), radii);
            // Few changes, then many, so tiles side by side run into one box.
            let n = if round < 8 { 1 + below(20) } else { 1 + below((w * h / 4) as u64) };
            let changes: Vec<usize> = (0..n).map(|_| below((w * h) as u64) as usize).collect();
            for &i in &changes {
                src[i] = [below(256) as u32, 0, 255];
            }
            let reach: usize = radii.iter().sum();
            let cells = changes.iter().map(|&i| ((i % w) / 2, (i / w) / 2));
            let before = kept.px.clone();
            let mut moved = Vec::new();
            for r in tiles(cells, (kept.w, kept.h), reach, TALL) {
                redo(&mut kept, &|i| src[i], (w, h), r, radii, &mut moved);
            }
            let whole = made(&src, (w, h), radii);
            assert_eq!(kept.px, whole.px, "{w}x{h} radii {radii:?}");
            let differ: Vec<(usize, usize)> = (0..whole.px.len())
                .filter(|&i| before[i] != whole.px[i])
                .map(|i| (i % whole.w, i / whole.w))
                .collect();
            let mut got = moved.clone();
            got.sort_by_key(|&(x, y)| (y, x));
            got.dedup();
            assert_eq!(got, differ, "every pixel that moved, reported, {w}x{h}");
        }
    }
}

#[test]
fn tiles_side_by_side_are_one_box() {
    use city_neon::layer_part::TILE;
    // A change in every column of the first row of tiles of a layer 5 tiles
    // and a bit wide: one box, the whole width; a change in tiles 0 and 2
    // alone: two boxes.
    let (lw, lh) = (5 * TILE + 3, 2 * TILE);
    let every = (0..lw).map(|x| (x, 2));
    assert_eq!(tiles(every, (lw, lh), 0, TALL), vec![[0, 0, lw, TILE]]);
    let apart = [(1, 1), (2 * TILE + 1, 1)].into_iter();
    assert_eq!(
        tiles(apart, (lw, lh), 0, TALL),
        vec![[0, 0, TILE, TILE], [2 * TILE, 0, 3 * TILE, TILE]]
    );
    // The reach takes in the tiles beside and below, and a run over a run of
    // the same columns is one box with it.
    let near = [(TILE - 1, TILE - 1)].into_iter();
    assert_eq!(tiles(near, (lw, lh), 2, TALL), vec![[0, 0, 2 * TILE, 2 * TILE]]);
    // Runs of other columns under each other stay apart.
    let step = [(1, 1), (TILE + 1, TILE + 1)].into_iter();
    assert_eq!(
        tiles(step, (lw, lh), 0, TALL),
        vec![[0, 0, TILE, TILE], [TILE, TILE, 2 * TILE, 2 * TILE]]
    );
    // Rows of the same run are one box, up to TALL rows of tiles: what a box
    // is made in stays a small block of the heap.
    let rows = TALL + 2;
    let col = (0..rows).map(|k| (1, k * TILE + 1));
    assert_eq!(
        tiles(col, (lw, rows * TILE), 0, TALL),
        vec![[0, 0, TILE, TALL * TILE], [0, TALL * TILE, TILE, rows * TILE]]
    );
    // At one row a box, each row of tiles is its own.
    let pair = [(1, 1), (1, TILE + 1)].into_iter();
    assert_eq!(tiles(pair, (lw, lh), 0, 1), vec![[0, 0, TILE, TILE], [0, TILE, TILE, 2 * TILE]]);
}
