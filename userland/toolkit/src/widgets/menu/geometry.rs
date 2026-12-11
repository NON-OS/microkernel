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

//! Where a menu panel, shadow and rows sit in `at`, which draw and hit
//! share.

use alloc::vec::Vec;

use super::row::Line;
use super::Menu;
use crate::decorations::Rect;
use crate::design::scale::scale;
use crate::design::size::{CONTROL_RADIUS, SPACE};
use crate::widgets::rect::inset;

/// The placed parts of a menu, in drawing pixels. `lines` holds one line per
/// item that fits, in item order, so the rows past the bottom are left out.
pub(super) struct Parts {
    pub(super) body: Rect,
    pub(super) shadow: Rect,
    pub(super) radius: u32,
    pub(super) row_radius: u32,
    pub(super) lines: Vec<Line>,
}

impl Menu<'_> {
    /// The panel fills `at` but the bottom rows the shadow drops into, and
    /// the shadow is the panel moved down by its drop. The rows stack from
    /// `SPACE.xs` inside the panel, each rounded `SPACE.xs` less than it, and
    /// a row that would cross the bottom padding is left out with those
    /// after it.
    pub(super) fn parts(&self, at: Rect) -> Parts {
        let s = scale();
        let sp = |d: u16| s.px(u32::from(d));
        let drop = Self::drop().min(at.h);
        let body = Rect { h: at.h - drop, ..at };
        let shadow = Rect { y: at.y.saturating_add(drop), ..body };
        let radius = s.px(CONTROL_RADIUS).min(body.h / 2).min(body.w / 2);
        let (widest_keys, widest_tag) = (self.widest().1, self.widest_tag());
        let rows = self.rows(at).zip(self.items);
        let lines = rows.map(|(row, item)| self.line(row, item, widest_keys, widest_tag)).collect();
        Parts { body, shadow, radius, row_radius: radius.saturating_sub(sp(SPACE.xs)), lines }
    }

    /// The body of each row that fits, in item order, as `parts` places
    /// them, without the text: `hit` runs on every pointer move, and the
    /// rows alone measure no word.
    pub(super) fn rows(&self, at: Rect) -> impl Iterator<Item = Rect> + '_ {
        let body = Rect { h: at.h - Self::drop().min(at.h), ..at };
        let inner = inset(body, scale().px(u32::from(SPACE.xs)));
        let bottom = inner.y.saturating_add(inner.h);
        let mut y = inner.y;
        self.items.iter().map_while(move |item| {
            let h = Self::row_h(item);
            let fits = y.saturating_add(h) <= bottom;
            let row = Rect { y, h, ..inner };
            y = y.saturating_add(h);
            fits.then_some(row)
        })
    }

    /// How many items, from the first, `draw` shows in `at`: the rest cross
    /// the bottom padding and are left out, so an app keeping a highlighted
    /// row keeps it among these.
    pub fn shown(&self, at: Rect) -> usize {
        self.parts(at).lines.len()
    }
}
