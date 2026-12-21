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
//! How much of a command's meta has room beside the command.
//!
//! The meta is laid right to left from the row's edge, on the same row as
//! the command that started the block. A long command, or a large text size,
//! leaves less room than it takes, and a piece drawn there would sit on the
//! command's own text and make both unreadable. So pieces are kept from the
//! edge inward while they clear the text, and the first that would not ends
//! the run: the outcome mark goes last, then the time, then the duration.

/// How many of `widths`, laid right to left from `right` with `gap` after
/// each that has width, end at or right of `floor`.
pub fn pieces_clear(widths: &[i32], right: i32, gap: i32, floor: i32) -> usize {
    let mut x = right;
    for (n, &w) in widths.iter().enumerate() {
        if w == 0 {
            continue;
        }
        if x - w < floor {
            return n;
        }
        x -= w + gap;
    }
    widths.len()
}
