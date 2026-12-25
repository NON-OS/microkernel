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

//! A row that grows with its text: with `wrap`, the label, the note and
//! the value break into as many lines as their columns need, and the row
//! is as tall as those lines (`height`). The lines are worked out at the
//! width the row is drawn at, as many as the text takes, none kept in a
//! buffer of fixed size. A wrapped row whose every line fits as one is the
//! row it was unwrapped: the same height and the same pixels. Drawn shorter
//! than `height`, it is drawn as an unwrapped row, each line cut to fit.

use alloc::vec::Vec;

use super::geometry::Parts;
use super::Row;
use crate::decorations::Rect;
use crate::design::scale::scale;
use crate::design::size::{LINE_GAP, SPACE};
use crate::widgets::text;

/// The byte ranges of each column's lines.
pub(super) struct Lines {
    pub(super) label: Vec<(usize, usize)>,
    pub(super) note: Vec<(usize, usize)>,
    pub(super) value: Vec<(usize, usize)>,
}

impl Lines {
    /// Whether each column is one line at most: the row is its unwrapped self.
    fn single(&self) -> bool {
        self.label.len() <= 1 && self.note.len() <= 1 && self.value.len() <= 1
    }
}

impl Row<'_> {
    /// The label, the note and the value break into lines rather than being
    /// cut, and the row grows to hold them: lay it out `height` tall.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// The row's height at `w` drawing pixels wide: `size`'s, or with `wrap`
    /// and a column of more than one line, the lines and a `SPACE.sm` above
    /// and below them when that is taller.
    pub fn height(&self, w: u32) -> u32 {
        let base = self.size().1;
        if !self.wrap {
            return base;
        }
        let at = Rect { x: 0, y: 0, w, h: base };
        let (p, lines) = (self.parts(at), self.lines_at(at));
        if lines.single() {
            return base;
        }
        let pad = scale().px(u32::from(SPACE.sm));
        base.max(self.stacked(&lines, &p).saturating_add(pad.saturating_mul(2)))
    }

    /// The lines of each column at `at`, each no wider than its column.
    pub(super) fn lines_at(&self, at: Rect) -> Lines {
        let p = self.parts(at);
        let wrap = |t: &str, w: u32| text::wrap_hard(t, w, p.px);
        Lines {
            label: wrap(self.label, p.label.w),
            note: self.note.map(|n| wrap(n, p.label.w)).unwrap_or_default(),
            value: self.value.map(|v| wrap(v, p.value.w)).unwrap_or_default(),
        }
    }

    /// The height of the taller of the two stacks.
    fn stacked(&self, lines: &Lines, p: &Parts) -> u32 {
        let (text, value) = stacks(lines, p.lh);
        text.max(value)
    }

    /// The lines to draw a wrapped row with at `at`: None when the row does
    /// not wrap, when every column is one line, or when `at` is shorter than
    /// the lines need, and the row is drawn as it is unwrapped.
    pub(super) fn wrapped(&self, at: Rect) -> Option<Lines> {
        if !self.wrap {
            return None;
        }
        let lines = self.lines_at(at);
        (!lines.single() && at.h >= self.height(at.w)).then_some(lines)
    }

    /// The tops of the first label line and the first value line of a
    /// wrapped row at `at`: each stack centred down the row.
    pub(super) fn wrapped_tops(&self, lines: &Lines, p: &Parts, at: Rect) -> (u32, u32) {
        let (text, value) = stacks(lines, p.lh);
        let top = |h: u32| at.y.saturating_add(at.h.saturating_sub(h) / 2);
        (top(text), top(value))
    }

    /// Whether every word of the label, the note and the value fits its
    /// column, so no line of a wrapped row breaks inside a word.
    pub(super) fn words_fit(&self, at: Rect) -> bool {
        let p = self.parts(at);
        let fits = |t: &str, w: u32| t.split_whitespace().all(|word| text::width(word, p.px) <= w);
        fits(self.label, p.label.w)
            && self.note.is_none_or(|n| fits(n, p.label.w))
            && self.value.is_none_or(|v| fits(v, p.value.w))
    }
}

/// The heights of a wrapped row's two stacks at `lh` a line: the label's
/// lines (one at least), then `LINE_GAP` and the note's; and the value's.
fn stacks(lines: &Lines, lh: u32) -> (u32, u32) {
    let label = lh.saturating_mul(lines.label.len().max(1) as u32);
    let note = match lines.note.len() {
        0 => 0,
        n => scale().px(LINE_GAP).saturating_add(lh.saturating_mul(n as u32)),
    };
    (label.saturating_add(note), lh.saturating_mul(lines.value.len() as u32))
}
