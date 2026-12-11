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
//! The heap when the whole heap of the class is refused: smaller heaps the
//! kernel may still map, and the refusal in words.

use crate::stats::say;
use nonos_libc::{heap_init_sized, heap_last_refusal, HeapError};

/// A heap below the class `heap` bytes the kernel maps, largest first,
/// in eighths down to half, while it still holds the class `models` bytes
/// and the engine slack; its bytes, or None.
pub fn smaller(heap: u64, models: u64) -> Option<u64> {
    let floor = models + crate::sizing::SLACK_MIB * (1 << 20);
    crate::text::steps_down(heap)
        .into_iter()
        .filter(|b| *b >= floor)
        .find(|b| usize::try_from(*b).is_ok_and(|b| heap_init_sized(b).is_ok()))
}

/// Why the heap was not made, in words.
pub fn refused(e: HeapError) -> &'static str {
    match e {
        HeapError::AlreadyInitialized => "a heap was made already",
        HeapError::MmapFailed => "the kernel mapped no such region",
        HeapError::NotInitialized | HeapError::NotContiguous => "the region was not one run",
    }
}

/// Where the kernel stopped mapping the heap: how many of its 64 MiB pieces
/// mapped, and what the next call returned, an errno or an address that did
/// not follow the last piece.
pub fn say_where() {
    let Some(r) = heap_last_refusal() else { return };
    match r.returned {
        e if e < 0 => say(format_args!(
            "[TIDE] heap: {} of {} pieces of 64 MiB mapped, then errno {}\n",
            r.mapped,
            r.wanted,
            -e
        )),
        at => say(format_args!(
            "[TIDE] heap: {} of {} pieces of 64 MiB mapped, then one at {at:#x}, not after the last\n",
            r.mapped, r.wanted
        )),
    }
}
