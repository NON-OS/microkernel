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
//! What the floats of a container leave below them: where a box that clears
//! them starts, and how far down the container must grow (float_ctx).

use super::FloatCtx;
use crate::browser::css::Clear;

impl FloatCtx {
    // The row a box with `clear` must start at to sit below the floats it clears.
    pub(in crate::browser::layout::boxmodel) fn clear_row(&self, clear: Clear, y: i32) -> i32 {
        let mut row = y;
        for r in &self.rects {
            let clears = match clear {
                Clear::Both => true,
                Clear::Left => r.is_left,
                Clear::Right => !r.is_left,
                Clear::None => false,
            };
            if clears {
                row = row.max(r.bottom);
            }
        }
        row
    }

    // The lowest bottom of any float, so the container grows to contain them.
    pub(in crate::browser::layout::boxmodel) fn max_bottom(&self) -> i32 {
        self.rects.iter().map(|r| r.bottom).max().unwrap_or(i32::MIN)
    }
}
