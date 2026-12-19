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

//! Where the kept strip lies and whether it shows. The rows themselves stay
//! with the driver, in a buffer of `ROWS_MAX` rows of the screen width, as
//! this crate allocates nothing.

use super::answer::{Answer, ROWS_MAX};
use nonos_gfx_wire::Rect;

/// The strip last handed, for a screen `width` by `height`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strip {
    pub top: u32,
    pub width: u32,
    pub height: u32,
    /// Shown now; false before the first rows and once the ask ended.
    pub shown: bool,
}

/// What the driver does after an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heed {
    Nothing,
    /// Write the kept rows over the screen.
    Lay,
    /// Show the picture again in this rect, which the strip covered.
    Restore(Rect),
}

impl Strip {
    pub fn new(width: u32, height: u32) -> Self {
        Strip { top: height, width, height, shown: false }
    }

    /// Words a driver keeps for a screen `width` wide.
    pub fn words_for(width: u32) -> usize {
        width as usize * ROWS_MAX as usize
    }

    pub fn rect(&self) -> Rect {
        let height = self.height.saturating_sub(self.top);
        Rect { x: 0, y: self.top, width: self.width, height }
    }

    /// Words of the strip shown now, from the start of the kept buffer.
    pub fn words(&self) -> usize {
        self.rect().height as usize * self.width as usize
    }

    pub fn heed(&mut self, a: Answer) -> Heed {
        match a {
            Answer::Show { top } => {
                (self.top, self.shown) = (top, true);
                Heed::Lay
            }
            // Restored from the higher of the two tops, so no row of the
            // old strip stays on the screen when the kernel moved it.
            Answer::Clear { top } if self.shown => {
                (self.top, self.shown) = (self.top.min(top), false);
                Heed::Restore(self.rect())
            }
            _ => Heed::Nothing,
        }
    }

    /// Whether a frame copying `rects` wrote over the strip shown.
    pub fn reached(&self, rects: &[Rect]) -> bool {
        self.shown && rects.iter().any(|r| r.y.saturating_add(r.height) > self.top)
    }

    /// The part of `r` above the strip shown, for a driver whose frames
    /// write straight to the scanout: copied whole, a frame would cover the
    /// strip until the rows were laid again.
    pub fn clip(&self, r: Rect) -> Option<Rect> {
        let height = match self.shown {
            false => r.height,
            true => r.height.min(self.top.saturating_sub(r.y)),
        };
        (height > 0).then_some(Rect { height, ..r })
    }
}
