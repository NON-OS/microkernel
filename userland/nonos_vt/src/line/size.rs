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
//! How a line is drawn: as it is, at twice the width (DECDWL), or as the top
//! or bottom half of text twice the height (DECDHL). A doubled line holds
//! half as many characters, each across two cells of the screen.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineSize {
    #[default]
    Single,
    Wide,
    TallTop,
    TallBottom,
}

impl LineSize {
    /// Each character takes two columns of the screen.
    pub fn doubled(self) -> bool {
        self != LineSize::Single
    }

    /// The characters a line of `cols` columns holds at this size.
    pub fn columns(self, cols: usize) -> usize {
        if self.doubled() {
            (cols / 2).max(1)
        } else {
            cols
        }
    }

    /// The character `off` pixels into a line of `cols` columns `adv`
    /// pixels wide, at this size: a doubled line's characters each span two
    /// columns, and a point past the last is the last.
    pub fn column_at(self, off: u32, adv: u32, cols: usize) -> usize {
        let step = if self.doubled() { 2 * adv } else { adv };
        ((off / step.max(1)) as usize).min(self.columns(cols) - 1)
    }
}
