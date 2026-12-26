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

//! Growing the page-table pool, pure: the aligned 2 MiB block carved out
//! of a run of frames, and a frame taken from the book or the book grown
//! by one block, never a frame from outside it.

use super::table_book::{Book, Taken, BLOCK};
use core::ops::DerefMut;

/// A run of 4 KiB frames: base and count.
type Run = (u64, u64);

/// The 2 MiB-aligned block inside a run of `frames` 4 KiB frames from
/// `start`, and the head and tail of the run around it, base and frames
/// each; None when the run holds no whole block.
pub fn carve(start: u64, frames: u64) -> Option<(u64, Run, Run)> {
    let end = start.checked_add(frames.checked_mul(4096)?)?;
    let base = start.checked_add(BLOCK - 1)? & !(BLOCK - 1);
    let top = base.checked_add(BLOCK).filter(|&t| t <= end)?;
    Some((base, (start, (base - start) / 4096), (top, (end - top) / 4096)))
}

/// A table frame from the book `book()` lends, growing it with `grow` (a
/// fresh 2 MiB block, or None) when every block is in use. `grow` runs
/// with the book not lent, so it may wait on other CPUs. None when it
/// cannot grow: the book is full, `grow` has no block, or the block is
/// refused, which `undo` then gives back. Never a frame from outside it.
pub fn take_or_grow<G: DerefMut<Target = Book>>(
    mut book: impl FnMut() -> G,
    mut grow: impl FnMut() -> Option<u64>,
    mut undo: impl FnMut(u64),
) -> Option<u64> {
    loop {
        let taken = book().take();
        match taken {
            Taken::Frame(pa) => return Some(pa),
            Taken::Full => return None,
            Taken::Grow => {
                let base = grow()?;
                let added = book().add(base);
                if !added {
                    undo(base);
                    return None;
                }
            }
        }
    }
}
