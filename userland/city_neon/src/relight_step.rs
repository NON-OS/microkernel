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
//! One frame lit from the last (relight.rs): the G-buffer changed pixels
//! found, then each pass made again only where what it reads changed: the
//! wet street in the columns beside a change (wet.rs), each bloom layer in
//! the tiles over a changed source pixel (layer_part.rs), and the soft
//! picture in the tiles over a pixel lit again. Every layer pixel that
//! changed marks the frame pixels that read it to be lit or blended again.

use alloc::vec::Vec;

use super::bloom::mark;
use super::gbuf::Gbuf;
use super::layer_part::{redo, tiles, TALL};
use super::light::{compose_some, depths};
use super::relight::{finish, same_row, Last};
use super::relight_scratch::Scratch;
use super::wet::reflect_columns;

fn split(c: u32) -> [u32; 3] {
    [(c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF]
}

pub(super) fn step(mut l: Last, g: &Gbuf, out: &mut [u32]) -> Last {
    let (w, h) = (g.w, g.h);
    // The lists of the frame, their room kept from the frame before (Scratch).
    let Scratch { mut dirty, mut changed, mut tight, mut wide, mut moved } =
        core::mem::take(&mut l.scratch);
    dirty.clear();
    changed.clear();
    tight.clear();
    wide.clear();
    moved.clear();
    dirty.resize(w * h, false);
    let mut rows = alloc::vec![false; h];
    for y in (0..h).filter(|&y| !same_row(g, &l.g, y)) {
        rows[y] = true;
        for (x, d) in dirty[y * w..(y + 1) * w].iter_mut().enumerate() {
            let i = y * w + x;
            let same = g.albedo[i] == l.g.albedo[i]
                && g.emit[i] == l.g.emit[i]
                && g.depth[i] == l.g.depth[i]
                && g.kind[i] == l.g.kind[i]
                && g.lift[i] == l.g.lift[i];
            if !same {
                *d = true;
                changed.push(i);
            }
        }
    }
    // The wet street, in the columns beside a change.
    let mut cols = alloc::vec![false; w];
    for &i in &changed {
        let x = i % w;
        cols[x.saturating_sub(1)..=(x + 1).min(w - 1)].fill(true);
    }
    for x in (0..w).filter(|&x| cols[x]) {
        let old: Vec<u32> = (0..h).map(|y| l.wet[y * w + x]).collect();
        reflect_columns(g, &mut l.wet, core::iter::once(x));
        for y in (0..h).filter(|&y| l.wet[y * w + x] != old[y]) {
            dirty[y * w + x] = true;
        }
    }
    // Each bloom layer, in the tiles over a changed source pixel.
    let t = &mut l.bloom.tight;
    for r in tiles(changed.iter().map(|&i| ((i % w) / 2, (i / w) / 2)), (t.w, t.h), 4, TALL) {
        redo(t, &|i| split(g.emit[i]), (w, h), r, &[2, 2], &mut tight);
    }
    let (t, wl) = (&l.bloom.tight, &mut l.bloom.wide);
    for r in tiles(tight.iter().map(|&(x, y)| (x / 2, y / 2)), (wl.w, wl.h), 6, TALL) {
        redo(wl, &|i| t.px[i], (t.w, t.h), r, &[3, 3], &mut wide);
    }
    let (tl, wl) = (&l.bloom.tight, &l.bloom.wide);
    mark(&mut dirty, (w, h), &tight, (tl.w, tl.h, 2));
    mark(&mut dirty, (w, h), &wide, (wl.w, wl.h, 4));
    let d = depths(g);
    if d != l.depths {
        dirty.fill(true);
        l.depths = d;
    }
    compose_some(g, &l.bloom, &l.wet, &mut l.lit, d, &dirty);
    // The soft picture, in the tiles over a pixel lit again that a row off
    // the sharp band reads (focus::read_rows).
    let mut blend = dirty.clone();
    if let Some(s) = &mut l.soft {
        let lit = &l.lit;
        let lit_again = super::dirty_runs::cells(&dirty, w);
        let read = super::focus::read_rows(s, h);
        // A row of tiles at a time: a box is made again only over rows read.
        for r in tiles(lit_again, (s.w, s.h), 2, 1)
            .into_iter()
            .filter(|r| read[r[1]..r[3]].contains(&true))
        {
            redo(s, &|i| split(lit[i]), (w, h), r, &[1, 1], &mut moved);
        }
        mark(&mut blend, (w, h), &moved, (s.w, s.h, 2));
    }
    finish(out, &l.lit, l.soft.as_ref(), &blend, (w, h));
    for y in (0..h).filter(|&y| rows[y]) {
        let r = y * w..(y + 1) * w;
        l.g.albedo[r.clone()].copy_from_slice(&g.albedo[r.clone()]);
        l.g.emit[r.clone()].copy_from_slice(&g.emit[r.clone()]);
        l.g.depth[r.clone()].copy_from_slice(&g.depth[r.clone()]);
        l.g.kind[r.clone()].copy_from_slice(&g.kind[r.clone()]);
        l.g.lift[r.clone()].copy_from_slice(&g.lift[r]);
    }
    l.scratch = Scratch { dirty, changed, tight, wide, moved };
    l
}
