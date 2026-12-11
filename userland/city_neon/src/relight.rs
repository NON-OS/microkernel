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
//! The light passes lit again only where the frame changed. A lit pixel
//! reads its own pixel of the G-buffer and the wet street, the four nearest
//! pixels of each bloom layer and the depth span of the fog; the focus then
//! blends it toward the four nearest of the softened picture. So the last
//! frame inputs and passes are kept, each made again only where what it
//! reads changed (relight_step.rs), and a pixel is lit again only when one
//! of the pixels it reads changed: the frame is the frame lit whole. A new
//! size or focus lights it whole, and with nothing changed the last frame
//! stands as it is.

use alloc::vec::Vec;

use super::bloom::{bloom, Bloom, Layer};
use super::focus::{soft, weight};
use super::gbuf::Gbuf;
use super::light::{compose_some, depths};
use super::palette::mix;
use super::wet::reflect;

pub(super) struct Last {
    pub g: Gbuf,
    pub wet: Vec<u32>,
    pub bloom: Bloom,
    pub depths: (i32, i32),
    pub focus: bool,
    /// The lit picture before the focus, and the soft picture it made.
    pub lit: Vec<u32>,
    pub soft: Option<Layer>,
    pub scratch: super::relight_scratch::Scratch,
}

#[derive(Default)]
pub struct Relight {
    pub(super) last: Option<Last>,
}

/// Whether row `y` of `a` and `b` is the same in every buffer.
pub(super) fn same_row(a: &Gbuf, b: &Gbuf, y: usize) -> bool {
    let r = y * a.w..(y + 1) * a.w;
    a.albedo[r.clone()] == b.albedo[r.clone()]
        && a.emit[r.clone()] == b.emit[r.clone()]
        && a.depth[r.clone()] == b.depth[r.clone()]
        && a.kind[r.clone()] == b.kind[r.clone()]
        && a.lift[r.clone()] == b.lift[r]
}

/// Blend the pixels `blend` names from `lit` into `out`: toward `soft` by
/// the focus weight off the sharp band, else as lit.
pub(super) fn finish(
    out: &mut [u32],
    lit: &[u32],
    soft: Option<&Layer>,
    blend: &[bool],
    (w, h): (usize, usize),
) {
    let mut row = Vec::new();
    for y in 0..h {
        for (lo, hi) in super::dirty_runs::runs(&blend[y * w..(y + 1) * w], super::dirty_runs::GAP)
        {
            let xs = (lo..hi).filter(|&x| blend[y * w + x]);
            match (soft.and_then(|_| weight(y, h)), soft) {
                (Some(k), Some(s)) => {
                    s.row_span(y, 2, (lo, hi), &mut row);
                    xs.for_each(|x| {
                        out[y * w + x] =
                            0xFF00_0000 | mix(lit[y * w + x] & 0x00FF_FFFF, row[x - lo], k)
                    });
                }
                _ => xs.for_each(|x| out[y * w + x] = lit[y * w + x]),
            }
        }
    }
}

impl Relight {
    /// Light the next frame from scratch.
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// Light `g` into `out` (focus softening its edges if `focus`), lighting
    /// again only what changed since the last frame.
    pub fn light(&mut self, g: &Gbuf, focus: bool, out: &mut [u32]) {
        let (w, h) = (g.w, g.h);
        let fits = |l: &Last| l.focus == focus && l.g.w == w && l.g.h == h;
        match self.last.take().filter(fits) {
            // Every input the same: the last frame stands.
            Some(l) if (0..h).all(|y| same_row(g, &l.g, y)) => self.last = Some(l),
            Some(l) => self.last = Some(super::relight_step::step(l, g, out)),
            None => {
                let (wet, b, d) = (reflect(g), bloom(&g.emit, w, h), depths(g));
                let mut lit = alloc::vec![0; w * h];
                let all = alloc::vec![true; w * h];
                compose_some(g, &b, &wet, &mut lit, d, &all);
                let soft = focus.then(|| soft(&lit, w, h));
                finish(out, &lit, soft.as_ref(), &all, (w, h));
                let mut kept = Gbuf::new(w, h);
                kept.albedo.copy_from_slice(&g.albedo);
                kept.emit.copy_from_slice(&g.emit);
                kept.depth.copy_from_slice(&g.depth);
                kept.kind.copy_from_slice(&g.kind);
                kept.lift.copy_from_slice(&g.lift);
                let scratch = Default::default();
                self.last =
                    Some(Last { g: kept, wet, bloom: b, depths: d, focus, lit, soft, scratch });
            }
        }
    }
}
