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

//! The natural widths of a tab strip, which its size and its layout share.

use crate::font::ttf::band;
use alloc::vec::Vec;

use super::Tabs;
use crate::design::scale::scale;
use crate::design::size::{SPACE, TABS_H};
use crate::design::text_role::TextRole;
use crate::widgets::text;

impl Tabs<'_> {
    /// Every tab at its natural width with `SPACE.xs` between them, by
    /// `TABS_H`, or the labels' line and air when the chosen text size draws
    /// it taller.
    pub fn size(&self) -> (u32, u32) {
        let s = scale();
        (self.span(&self.widths()), band(s.px(TABS_H), Self::px(), 1, s.px(8)))
    }

    /// The body text size the labels are drawn at.
    pub(super) fn px() -> f32 {
        scale().font(TextRole::Body.px())
    }

    /// The natural width of each tab: its label and any lead plus `SPACE.md`
    /// each side.
    pub(super) fn widths(&self) -> Vec<u32> {
        let pad = scale().px(u32::from(SPACE.md)).saturating_mul(2);
        let px = Self::px();
        let each = |(i, l): (usize, &&str)| {
            text::width(l, px).saturating_add(pad).saturating_add(self.lead_w(i))
        };
        self.labels.iter().enumerate().map(each).collect()
    }

    /// The width `widths` take laid end to end with the gaps between them.
    pub(super) fn span(&self, widths: &[u32]) -> u32 {
        let n = u32::try_from(widths.len().saturating_sub(1)).unwrap_or(u32::MAX);
        let gaps = scale().px(u32::from(SPACE.xs)).saturating_mul(n);
        widths.iter().fold(gaps, |sum, w| sum.saturating_add(*w))
    }
}
