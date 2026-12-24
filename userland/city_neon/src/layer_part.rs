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
//! A halved and blurred layer (bloom.rs, focus.rs) made again only where
//! its source changed. A layer pixel is the mean of four source pixels,
//! then box-blurred by each radius in turn; after blurs of radii r1, r2, ...
//! it reads only the halved pixels within r1 + r2 + ... of it. So a box of
//! the layer is made again from the halved pixels within that reach of it,
//! blurred on its own: within the box every value is that of the whole layer,
//! and where the reach meets the layer edge the clamp is the layer.

use alloc::vec::Vec;

use super::bloom::Layer;

/// A layer box: left, top, right, bottom, the last two exclusive.
pub type Box = [usize; 4];

/// The side of the tiles a layer is made again by.
pub const TILE: usize = 8;
/// The most rows of tiles a bloom box takes: what it is made in stays a
/// block of the size a row of 16-pixel tiles took, well under a MiB
/// (heap_4k.rs).
pub const TALL: usize = 4;

/// Make `l` again within `r` from `src` (a `sw` by `sh` picture read
/// through `get`), halved then blurred by each of `radii`; every layer
/// pixel whose value changed is pushed to `moved`.
pub fn redo(
    l: &mut Layer,
    get: &impl Fn(usize) -> [u32; 3],
    (sw, sh): (usize, usize),
    r: Box,
    radii: &[usize],
    moved: &mut Vec<(usize, usize)>,
) {
    let reach: usize = radii.iter().sum();
    let (x0, y0) = (r[0].saturating_sub(reach), r[1].saturating_sub(reach));
    let (x1, y1) = ((r[2] + reach).min(l.w), (r[3] + reach).min(l.h));
    let (w, h) = (x1 - x0, y1 - y0);
    let mut px = alloc::vec![[0u32; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let (ly, lx) = (y0 + y, x0 + x);
            let mut s = [0u32; 3];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = get(((2 * ly + dy).min(sh - 1)) * sw + (2 * lx + dx).min(sw - 1));
                (0..3).for_each(|k| s[k] += p[k]);
            }
            px[y * w + x] = s.map(|v| v / 4);
        }
    }
    let mut part = Layer { w, h, px };
    for &radius in radii {
        part.blur(radius);
    }
    for ly in r[1]..r[3].min(l.h) {
        for lx in r[0]..r[2].min(l.w) {
            let v = part.px[(ly - y0) * w + (lx - x0)];
            let at = ly * l.w + lx;
            if l.px[at] != v {
                l.px[at] = v;
                moved.push((lx, ly));
            }
        }
    }
}

/// The tiles of a layer `lw` by `lh` that a change at any of `cells` can
/// move, blurred `reach` each way (at most a tile), as boxes: each run of
/// such tiles side by side in a row of tiles is one box, and a run under a
/// run of the same columns joins it, up to `tall` rows, so the halo a box is made from is read
/// once for them all, not once for each tile. Small tiles keep a scattered
/// change to little more than its reach; any box is the layer made whole.
pub fn tiles(
    cells: impl Iterator<Item = (usize, usize)>,
    (lw, lh): (usize, usize),
    reach: usize,
    tall: usize,
) -> Vec<Box> {
    let (tw, th) = (lw.div_ceil(TILE), lh.div_ceil(TILE));
    let mut hit = alloc::vec![false; tw * th];
    for (x, y) in cells.filter(|&(x, y)| x < lw && y < lh) {
        let (x0, x1) = (x.saturating_sub(reach) / TILE, (x + reach).min(lw - 1) / TILE);
        let (y0, y1) = (y.saturating_sub(reach) / TILE, (y + reach).min(lh - 1) / TILE);
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                hit[ty * tw + tx] = true;
            }
        }
    }
    let mut boxes: Vec<Box> = Vec::new();
    // The boxes that end where the row of tiles being read begins.
    let (mut open, mut next): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    for ty in 0..th {
        let row = &hit[ty * tw..(ty + 1) * tw];
        let mut tx = 0;
        while tx < tw {
            if !row[tx] {
                tx += 1;
                continue;
            }
            let start = tx;
            while tx < tw && row[tx] {
                tx += 1;
            }
            let y = ty * TILE;
            let b = [start * TILE, y, (tx * TILE).min(lw), (y + TILE).min(lh)];
            // A run under a box of the same columns extends it down: the
            // halo of the box is read once for both.
            let joins = |&i: &usize| {
                let a = boxes[i];
                a[0] == b[0] && a[2] == b[2] && a[3] - a[1] < tall * TILE
            };
            match open.iter().copied().find(joins) {
                Some(i) => {
                    boxes[i][3] = b[3];
                    next.push(i);
                }
                None => {
                    next.push(boxes.len());
                    boxes.push(b);
                }
            }
        }
        core::mem::swap(&mut open, &mut next);
        next.clear();
    }
    boxes
}
