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
//! pixel that moved reported.

use city_neon::bloom::Layer;
use city_neon::layer_part::{redo, tiles};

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
    for (w, h, radii) in [(96, 54, &[2usize, 2][..]), (51, 37, &[3, 3][..]), (130, 70, &[1, 1][..]), (9, 7, &[2, 2][..])] {
        for _ in 0..12 {
            let mut src: Vec<[u32; 3]> = (0..w * h).map(|_| [below(256) as u32, below(256) as u32, below(256) as u32]).collect();
            let mut kept = made(&src, (w, h), radii);
            let changes: Vec<usize> = (0..1 + below(20)).map(|_| below((w * h) as u64) as usize).collect();
            for &i in &changes {
                src[i] = [below(256) as u32, 0, 255];
            }
            let reach: usize = radii.iter().sum();
            let cells = changes.iter().map(|&i| ((i % w) / 2, (i / w) / 2));
            let before = kept.px.clone();
            let mut moved = Vec::new();
            for r in tiles(cells, (kept.w, kept.h), reach) {
                redo(&mut kept, &|i| src[i], (w, h), r, radii, &mut moved);
            }
            let whole = made(&src, (w, h), radii);
            assert_eq!(kept.px, whole.px, "{w}x{h} radii {radii:?}");
            let differ: Vec<(usize, usize)> =
                (0..whole.px.len()).filter(|&i| before[i] != whole.px[i]).map(|i| (i % whole.w, i / whole.w)).collect();
            let mut got = moved.clone();
            got.sort_by_key(|&(x, y)| (y, x));
            got.dedup();
            assert_eq!(got, differ, "every pixel that moved, reported, {w}x{h}");
        }
    }
}
