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
//! The light passes lit again only where the frame changed. A lit row reads
//! its own row of the G-buffer and the wet street, two rows of each bloom
//! layer and the depth span of the fog; the focus then blends a row toward two
//! rows of the softened picture. So the inputs of the last frame are kept, and a
//! row is lit again only when one of the rows it reads changed: the frame
//! is then the frame lit whole. A new size, focus or depth span lights it
//! whole, and with nothing changed the last frame stands as it is.

use alloc::vec::Vec;

use super::bloom::{bloom, Bloom, Layer};
use super::focus::{blend_row, soft, weight};
use super::gbuf::Gbuf;
use super::light::{compose_rows, depths};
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

/// Whether row `y` reads the same in `a` and `b`, read `scale` times over.
fn same_sources(a: &Layer, b: &Layer, y: usize, scale: usize) -> bool {
    let (r0, r1) = a.sources(y, scale);
    a.same_row(b, r0) && a.same_row(b, r1)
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
        let rows: Vec<bool> = match &last {
            None => alloc::vec![true; h],
            Some(l) => (0..h)
                .map(|y| {
                    let r = y * w..(y + 1) * w;
                    !(same_row(g, &l.g, y)
                        && wet[r.clone()] == l.wet[r]
                        && same_sources(&b.tight, &l.bloom.tight, y, 2)
                        && same_sources(&b.wide, &l.bloom.wide, y, 4))
                })
                .collect(),
        };
        let (mut kept, mut lit, old_soft) = match last {
            Some(l) => (l.g, l.lit, l.soft),
            None => (Gbuf::new(w, h), alloc::vec![0; w * h], None),
        };
        compose_rows(g, &b, &wet, &mut lit, d, &rows);
        let soft_now = focus.then(|| soft(&lit, w, h));
        let mut row = Vec::new();
        for y in 0..h {
            let r = y * w..(y + 1) * w;
            let k = soft_now.as_ref().and_then(|_| weight(y, h));
            let moved = |s: &Layer| old_soft.as_ref().is_none_or(|o| !same_sources(s, o, y, 2));
            if rows[y] || k.is_some_and(|_| soft_now.as_ref().is_some_and(moved)) {
                out[r.clone()].copy_from_slice(&lit[r]);
                if let (Some(k), Some(s)) = (k, &soft_now) {
                    blend_row(out, s, (w, y), k, &mut row);
                }
            }
            if rows[y] {
                let r = y * w..(y + 1) * w;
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
