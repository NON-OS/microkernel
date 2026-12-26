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

use alloc::string::String;
use alloc::vec::Vec;

use super::canvas::Canvas;
use super::ink::{latin1, put, put_short, width, Style};
use super::layout::Layout;
use super::spots::Press;
use super::theme::{BAR, DIM, FG, HINT, ON_BAR, RULE};
use super::wrap::wrap;

pub use super::row::Row;

/// Where a list goes and how tall its rows are.
#[derive(Clone, Copy)]
pub struct Rows {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub row_h: u32,
    pub middle: u32,
    /// How far in from `x` the text starts.
    pub indent: u32,
    /// Every row shows its help, not the selected one alone.
    pub open: bool,
}

impl Rows {
    /// The whole content column, with rows of the ordinary height.
    pub fn column(l: &Layout) -> Self {
        Self {
            x: l.col_x,
            y: l.body_y,
            w: l.col_w,
            row_h: l.row_h,
            middle: l.px(230),
            indent: 0,
            open: false,
        }
    }

    fn help(&self, l: &Layout, row: &Row, lit: bool) -> Vec<String> {
        if row.help.is_empty() || !(lit || row.shut || self.open) {
            return Vec::new();
        }
        let room = self.w.saturating_sub(self.indent);
        wrap(&latin1(row.help), room, |s| width(l, s, Style::Hint))
    }

    /// How tall `row` is drawn.
    pub fn height(&self, l: &Layout, row: &Row, lit: bool) -> u32 {
        match self.help(l, row, lit).len() as u32 {
            0 => self.row_h,
            n => 2 * l.pad + Style::Body.step(l) + n * Style::Hint.step(l),
        }
    }

    /// The rows one under another; the selected one is a solid bar that
    /// holds its own help, and each of the others stands on a hairline.
    /// Returns the bottom edge of the list.
    pub fn draw(&self, cv: &mut Canvas, rows: &[Row], sel: usize) -> u32 {
        let l = cv.l;
        let mut y = self.y;
        for (i, row) in rows.iter().enumerate() {
            let h = self.height(&l, row, i == sel);
            if i == sel {
                let left = self.x.saturating_sub(l.reach);
                cv.fill(left, y, self.w + 2 * l.reach, h, BAR);
            } else if i + 1 != sel && i + 1 != rows.len() {
                cv.fill(self.x, y + h - l.hair, self.w, l.hair, RULE);
            }
            self.text(cv, &l, y, row, i == sel);
            let left = self.x.saturating_sub(l.reach);
            cv.spot((left, y, self.w + 2 * l.reach, h), Press::Row(i as i32 - sel as i32));
            y += h;
        }
        y
    }

    fn text(&self, cv: &mut Canvas, l: &Layout, y: u32, row: &Row, lit: bool) {
        let (name, rest) = match (lit, row.shut) {
            (true, _) => (ON_BAR, ON_BAR),
            (false, true) => (DIM, DIM),
            (false, false) => (FG, HINT),
        };
        let x = self.x + self.indent;
        let help = self.help(l, row, lit);
        let line = Style::Body.step(l);
        let top = if help.is_empty() { y + self.row_h.saturating_sub(line) / 2 } else { y + l.pad };
        let how = if lit { Style::Strong } else { Style::Body };
        let value = latin1(row.value);
        let at = (self.x + self.w).saturating_sub(width(l, &value, Style::Body));
        put(cv, at, top, &value, Style::Body, rest);
        let middle = x + self.middle;
        let end = if row.about.is_empty() { at } else { middle };
        put_short(cv, x..end, top, &latin1(row.name), how, name);
        put_short(cv, middle..at, top, &latin1(row.about), Style::Body, rest);
        for (n, text) in help.iter().enumerate() {
            let at = top + line + n as u32 * Style::Hint.step(l);
            put(cv, x, at, text, Style::Hint, rest);
        }
    }
}

/// A list down the content column; returns its bottom edge.
pub fn list(cv: &mut Canvas, rows: &[Row], sel: usize) -> u32 {
    Rows::column(&cv.l).draw(cv, rows, sel)
}

/// The same with the help of every row in view, for a choice between a few.
pub fn choice(cv: &mut Canvas, rows: &[Row], sel: usize) -> u32 {
    Rows { open: true, ..Rows::column(&cv.l) }.draw(cv, rows, sel)
}
