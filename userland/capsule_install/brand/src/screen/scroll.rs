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

//! A list longer than the space it has: a run of its rows that keeps the
//! selected one in view, and under it which rows those are.

use alloc::format;

use super::canvas::Canvas;
use super::ink::{put, Style};
use super::layout::window;
use super::rows::{Row, Rows};
use super::theme::HINT;

/// The rows on screen: the first, how many, and the bottom edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub first: usize,
    pub rows: usize,
    pub end: u32,
}

/// Draw `rows` in at most `room` pixels.
pub fn draw(cv: &mut Canvas, at: &Rows, rows: &[Row], sel: usize, room: u32) -> Shown {
    let l = cv.l;
    let tallest = rows.iter().map(|r| at.height(&l, r, true)).max().unwrap_or(0);
    // The rows not selected are lower, but for those that show their help too.
    let other = if at.open { tallest } else { at.row_h };
    let fits = |room: u32| 1 + room.saturating_sub(tallest) / other.max(1);
    let all = rows.len() as u32;
    let count = Style::Hint.step(&l) + l.pad;
    let room = if fits(room) >= all { room } else { room.saturating_sub(count) };
    let (first, shown) = window(all, fits(room), sel as u32);
    let (first, shown) = (first as usize, shown as usize);
    let mut end = at.draw(cv, &rows[first..first + shown], sel - first.min(sel));
    if (shown as u32) < all {
        let s = format!("{} to {} of {all}", first + 1, first + shown);
        put(cv, at.x, end + l.pad, &s, Style::Hint, HINT);
        end += count;
    }
    Shown { first, rows: shown, end }
}
