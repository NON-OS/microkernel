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
//! The ink of the duration beside a command block.
//! The VT420 rectangle operations xterm offers: fill (DECFRA), erase
//! (DECERA) and copy (DECCRA) a block of the screen. Corners count from 1,
//! from the scroll region's top in origin mode; a corner past the screen is
//! held to it, and a rectangle whose corners cross is left alone.

use alloc::vec::Vec;

use super::state::Term;
use crate::cell::{attr, Cell};
use crate::params::Params;

/// Rows `top..=bot` and columns `left..=right` of the screen, from 0.
#[derive(Clone, Copy)]
struct Rect {
    top: usize,
    left: usize,
    bot: usize,
    right: usize,
}

impl Term {
    /// The rectangle parameters `at..at + 4` name.
    fn rect_at(&self, p: &Params, at: usize) -> Option<Rect> {
        let off = if self.modes.origin { self.scr_ref().top } else { 0 };
        let row = |i: usize, d: u16| (p.count(i, d) as usize - 1 + off).min(self.rows - 1);
        let col = |i: usize, d: u16| (p.count(i, d) as usize - 1).min(self.cols - 1);
        let r = Rect {
            top: row(at, 1),
            left: col(at + 1, 1),
            bot: row(at + 2, self.rows as u16),
            right: col(at + 3, self.cols as u16),
        };
        (r.top <= r.bot && r.left <= r.right).then_some(r)
    }

    fn put_rect(&mut self, r: Rect, cell: Cell) {
        for y in r.top..=r.bot {
            self.scr().lines[y].erase(r.left, r.right + 1, cell);
            self.touch(y);
        }
    }

    /// DECFRA: the rectangle filled with character `Pc` in the pen's colours
    /// and attributes. Only a printable character fills, as on a VT420.
    pub(super) fn fill_rect(&mut self, p: &Params) {
        let printable = |c: &char| matches!(*c as u32, 0x20..=0x7E | 0xA0..=0xFF);
        let Some(ch) = char::from_u32(u32::from(p.get(0))).filter(printable) else { return };
        let Some(r) = self.rect_at(p, 1) else { return };
        let pen = self.scr_ref().cur.pen;
        let cell =
            Cell { ch, fg: pen.fg, bg: pen.bg, attr: pen.attr & attr::PEN, link: 0, mark: 0 };
        self.put_rect(r, cell);
    }

    /// DECERA: the rectangle blanked.
    pub(super) fn erase_rect(&mut self, p: &Params) {
        let Some(r) = self.rect_at(p, 0) else { return };
        let blank = self.scr_ref().blank();
        self.put_rect(r, blank);
    }

    /// DECCRA: the rectangle copied with its top left corner to row `Ptd`,
    /// column `Pld`. The one page there is is both source and destination,
    /// and what lands past the screen's edge is dropped.
    pub(super) fn copy_rect(&mut self, p: &Params) {
        let Some(r) = self.rect_at(p, 0) else { return };
        let off = if self.modes.origin { self.scr_ref().top } else { 0 };
        let (dy, dx) = (p.count(5, 1) as usize - 1 + off, p.count(6, 1) as usize - 1);
        let rows: Vec<Vec<Cell>> = (r.top..=r.bot)
            .map(|y| (r.left..=r.right).map(|x| self.scr_ref().lines[y].cell(x)).collect())
            .collect();
        let (height, width) = (self.rows, self.cols);
        for (i, row) in rows.iter().enumerate() {
            let y = dy + i;
            if y >= height {
                break;
            }
            for (j, &c) in row.iter().enumerate().filter(|(j, _)| dx + j < width) {
                self.scr().lines[y].put(dx + j, Cell { mark: 0, ..c });
            }
            self.touch(y);
        }
    }
}
