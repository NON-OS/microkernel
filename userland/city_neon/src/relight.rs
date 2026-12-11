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
//! the inputs of frame are kept, and a pixel is lit again only when one of the
//! pixels it reads changed: the frame is then the frame lit whole. A new size, focus or depth span lights it
//! whole, and with nothing changed the last frame stands as it is.

use alloc::vec::Vec;

use super::bloom::{bloom, Bloom, Layer};
use super::focus::{soft, weight};
use super::palette::mix;
use super::gbuf::Gbuf;
use super::light::{compose_some, depths};
use super::wet::reflect;

struct Last {
    g: Gbuf,
    wet: Vec<u32>,
    bloom: Bloom,
    depths: (i32, i32),
    focus: bool,
    /// The lit picture before the focus, and the soft picture it made.
    lit: Vec<u32>,
    soft: Option<Layer>,
}

#[derive(Default)]
pub struct Relight {
    last: Option<Last>,
}

/// Mark in `dirty` (a `w` by `h` frame) every pixel that reads a pixel of
/// layer `a` that differs from `b`, the frame `scale` times the layer:
/// frame pixel x reads layer columns (x * 16 / scale - 8) / 16 and the next,
/// so a layer column l is read from at most columns (l - 1) * scale to
/// (l + 2) * scale, and rows alike.
fn mark(dirty: &mut [bool], (w, h): (usize, usize), a: &Layer, b: Option<&Layer>, scale: usize) {
    for ly in 0..a.h {
        for lx in 0..a.w {
            let i = ly * a.w + lx;
            if b.is_some_and(|b| b.w == a.w && b.h == a.h && a.px[i] == b.px[i]) {
                continue;
            }
            let (x0, x1) = (lx.saturating_sub(1) * scale, ((lx + 2) * scale + 1).min(w));
            let (y0, y1) = (ly.saturating_sub(1) * scale, ((ly + 2) * scale + 1).min(h));
            for y in y0..y1 {
                dirty[y * w + x0..y * w + x1].fill(true);
            }
        }
    }
}

/// Whether row `y` of `a` and `b` is the same in every buffer.
fn same_row(a: &Gbuf, b: &Gbuf, y: usize) -> bool {
    let r = y * a.w..(y + 1) * a.w;
    a.albedo[r.clone()] == b.albedo[r.clone()]
        && a.emit[r.clone()] == b.emit[r.clone()]
        && a.depth[r.clone()] == b.depth[r.clone()]
        && a.kind[r.clone()] == b.kind[r.clone()]
        && a.lift[r.clone()] == b.lift[r]
}

impl Relight {
    /// Light the next frame from scratch.
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// Light `g` into `out` (focus softening its edges if `focus`), lighting
    /// again only the rows whose inputs changed since the last frame.
    pub fn light(&mut self, g: &Gbuf, focus: bool, out: &mut [u32]) {
        let (w, h) = (g.w, g.h);
        // Every input the same: the last frame stands.
        let unmoved = |l: &Last| l.focus == focus && l.g.w == w && l.g.h == h && (0..h).all(|y| same_row(g, &l.g, y));
        if self.last.as_ref().is_some_and(unmoved) {
            return;
        }
        let (wet, b, d) = (reflect(g), bloom(&g.emit, w, h), depths(g));
        let last = self.last.take().filter(|l| l.g.w == w && l.g.h == h && l.depths == d && l.focus == focus);
        let mut dirty: Vec<bool> = match &last {
            None => alloc::vec![true; w * h],
            Some(l) => (0..w * h)
                .map(|i| {
                    g.albedo[i] != l.g.albedo[i]
                        || g.emit[i] != l.g.emit[i]
                        || g.depth[i] != l.g.depth[i]
                        || g.kind[i] != l.g.kind[i]
                        || g.lift[i] != l.g.lift[i]
                        || wet[i] != l.wet[i]
                })
                .collect(),
        };
        if let Some(l) = &last {
            mark(&mut dirty, (w, h), &b.tight, Some(&l.bloom.tight), 2);
            mark(&mut dirty, (w, h), &b.wide, Some(&l.bloom.wide), 4);
        }
        let (mut kept, mut lit, old_soft) = match last {
            Some(l) => (l.g, l.lit, l.soft),
            None => (Gbuf::new(w, h), alloc::vec![0; w * h], None),
        };
        compose_some(g, &b, &wet, &mut lit, d, &dirty);
        let soft_now = focus.then(|| soft(&lit, w, h));
        // What the focus blends again: the pixels lit again, and those that
        // read a soft pixel that changed.
        let mut blend = dirty.clone();
        if let Some(s) = &soft_now {
            mark(&mut blend, (w, h), s, old_soft.as_ref(), 2);
        }
        let mut row = Vec::new();
        for y in 0..h {
            let r = y * w..(y + 1) * w;
            if !blend[r.clone()].contains(&true) {
                continue;
            }
            let k = soft_now.as_ref().and_then(|_| weight(y, h));
            if let (Some(k), Some(s)) = (k, &soft_now) {
                s.row(y, 2, w, &mut row);
                for x in (0..w).filter(|&x| blend[y * w + x]) {
                    let i = y * w + x;
                    out[i] = 0xFF00_0000 | mix(lit[i] & 0x00FF_FFFF, row[x], k);
                }
            } else {
                for x in (0..w).filter(|&x| blend[y * w + x]) {
                    out[y * w + x] = lit[y * w + x];
                }
            }
            if dirty[r.clone()].contains(&true) {
                kept.albedo[r.clone()].copy_from_slice(&g.albedo[r.clone()]);
                kept.emit[r.clone()].copy_from_slice(&g.emit[r.clone()]);
                kept.depth[r.clone()].copy_from_slice(&g.depth[r.clone()]);
                kept.kind[r.clone()].copy_from_slice(&g.kind[r.clone()]);
                kept.lift[r.clone()].copy_from_slice(&g.lift[r]);
            }
        }
        self.last = Some(Last { g: kept, wet, bloom: b, depths: d, focus, lit, soft: soft_now });
    }
}
