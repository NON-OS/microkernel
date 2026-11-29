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

//! The almanac's head: its title, how many commands are known of all of
//! them, and the chapters across, the open one in cyan.

use nonos_app_skeleton::PaintBuffer;

use super::{Book, CHAPTERS};
use crate::paint::metrics::Metrics;
use crate::world::text::{text, Ink};

impl Book {
    /// The head of a page `cols` cells wide at `(x0, y0)`.
    pub(super) fn head(
        &self,
        fb: &mut PaintBuffer,
        m: &Metrics,
        ink: &Ink,
        (x0, y0, cols): (u32, u32, u32),
        right: u32,
    ) {
        let at = |c: u32, r: u32| (x0 + (c + 2) * m.adv, y0 + r * m.lh + m.lh / 2);
        text(fb, m, at(0, 0), b"THE ALMANAC", ink.cyan, right);
        let (all, known) = self.tally();
        let tally = alloc::format!("{known} of {all} commands known");
        text(
            fb,
            m,
            at(cols.saturating_sub(4 + tally.len() as u32), 0),
            tally.as_bytes(),
            ink.dim,
            right,
        );
        let mut c = 0;
        for (i, name) in CHAPTERS.iter().enumerate() {
            let colour = if i == self.chapter { ink.cyan } else { ink.dim };
            text(fb, m, at(c, 1), name.as_bytes(), colour, right);
            c += name.len() as u32 + 3;
        }
    }
}
