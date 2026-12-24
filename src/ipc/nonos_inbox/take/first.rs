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

//! Putting one message back first in line, with no memory to spare.
//!
//! The queue has room for it: it was taken from this queue a moment ago,
//! under the same registry lock. It goes in at the back, then every message
//! that was behind it comes round once from the front to the back, so the
//! order is the order it was before. Nothing is set aside on the side, so
//! a full queue under a heap that has nothing left needs no allocation.

/// Put `first` before the `behind` messages now in line. `pop` and `push`
/// take from the front and add at the back. A message the queue refuses is
/// handed to `lost`, which zeroes it.
pub(super) fn put_first<T>(
    behind: usize,
    first: T,
    mut pop: impl FnMut() -> Option<T>,
    mut push: impl FnMut(T) -> Result<(), T>,
    mut lost: impl FnMut(T),
) {
    if let Err(m) = push(first) {
        lost(m);
    }
    for _ in 0..behind {
        let Some(m) = pop() else {
            return;
        };
        if let Err(m) = push(m) {
            lost(m);
        }
    }
}
