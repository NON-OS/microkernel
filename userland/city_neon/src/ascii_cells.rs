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

//! The character of each cell, kept from the frame before: a cell whose
//! pixels are the ones it was set from keeps its character, ink and ground,
//! and only a cell that changed is set again. A still city in type is then
//! only compared, never worked out again. The same picture either way.

use alloc::vec::Vec;

use super::ascii::{set, Type, CELL};

#[derive(Default)]
pub struct Cells {
    /// The picture size the cells were set for.
    size: (usize, usize),
    /// The picture the characters were set from, and each cell's character.
    seen: Vec<u32>,
    types: Vec<Type>,
}

impl Cells {
    /// What the cache holds, in bytes.
    pub fn bytes(&self) -> usize {
        self.seen.capacity() * 4 + self.types.capacity() * core::mem::size_of::<Type>()
    }

    /// Forget every cell: the next frame sets each one again.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// The character of every cell of `out` (`w` by `h`, cells of `CELL`,
    /// a row of cells after another), set again only where a pixel changed.
    /// With no room for what it keeps, each cell is set as it was before
    /// there was a cache.
    pub fn of(&mut self, out: &[u32], (w, h): (usize, usize)) -> Vec<Type> {
        let (cw, ch) = CELL;
        let cells = w.div_ceil(cw) * h.div_ceil(ch);
        let kept = self.size == (w, h) && self.seen.len() == w * h && self.types.len() == cells;
        if !kept && !self.start(out, (w, h), cells) {
            return all(out, (w, h));
        }
        let mut cell = Vec::with_capacity(cw * ch);
        let mut i = 0;
        for cy in (0..h).step_by(ch) {
            for cx in (0..w).step_by(cw) {
                let span = |y: usize| y * w + cx..y * w + (cx + cw).min(w);
                let rows = cy..(cy + ch).min(h);
                if !kept || rows.clone().any(|y| out[span(y)] != self.seen[span(y)]) {
                    cell.clear();
                    for y in rows {
                        cell.extend_from_slice(&out[span(y)]);
                        self.seen[span(y)].copy_from_slice(&out[span(y)]);
                    }
                    self.types[i] = set(&cell);
                }
                i += 1;
            }
        }
        self.types.clone()
    }

    /// Take room for a picture `w` by `h` of `cells` cells, or hold nothing.
    fn start(&mut self, out: &[u32], (w, h): (usize, usize), cells: usize) -> bool {
        self.forget();
        let blank = Type { face: 0, ink: 0, ground: 0 };
        if self.seen.try_reserve_exact(w * h).is_err()
            || self.types.try_reserve_exact(cells).is_err()
        {
            self.forget();
            return false;
        }
        self.seen.extend_from_slice(&out[..w * h]);
        self.types.resize(cells, blank);
        self.size = (w, h);
        true
    }
}

/// Every cell of `out` set from its pixels, nothing kept.
pub fn all(out: &[u32], (w, h): (usize, usize)) -> Vec<Type> {
    let (cw, ch) = CELL;
    let mut types = Vec::with_capacity(w.div_ceil(cw) * h.div_ceil(ch));
    let mut cell = Vec::with_capacity(cw * ch);
    for cy in (0..h).step_by(ch) {
        for cx in (0..w).step_by(cw) {
            cell.clear();
            for y in cy..(cy + ch).min(h) {
                cell.extend_from_slice(&out[y * w + cx..y * w + (cx + cw).min(w)]);
            }
            types.push(set(&cell));
        }
    }
    types
}
