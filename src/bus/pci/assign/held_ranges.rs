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

//! The address ranges firmware placed BARs in, recorded before any BAR is
//! assigned, so the window allocator never hands out a range a device
//! already decodes. Memory and I/O ranges are kept apart.

use spin::Mutex;

/// Ranges one kind of window can record. A machine with more held BARs of
/// one kind than this gets none assigned by the kernel (run.rs).
pub(super) const CAPACITY: usize = 128;

struct Ranges {
    held: [(u64, u64); CAPACITY],
    count: usize,
}

static MEMORY: Mutex<Ranges> = Mutex::new(Ranges { held: [(0, 0); CAPACITY], count: 0 });
static IO: Mutex<Ranges> = Mutex::new(Ranges { held: [(0, 0); CAPACITY], count: 0 });

fn ranges(is_io: bool) -> &'static Mutex<Ranges> {
    if is_io {
        &IO
    } else {
        &MEMORY
    }
}

/// Record that a BAR decodes `size` bytes from `base`. False when the record
/// is full or the range wraps: then the range cannot be kept clear.
pub(super) fn note(is_io: bool, base: u64, size: u64) -> bool {
    let Some(end) = base.checked_add(size) else { return false };
    let mut r = ranges(is_io).lock();
    let at = r.count;
    let Some(slot) = r.held.get_mut(at) else { return false };
    *slot = (base, end);
    r.count = at + 1;
    true
}

/// Run `f` over the ranges recorded for one kind of window.
pub(super) fn with<T>(is_io: bool, f: impl FnOnce(&[(u64, u64)]) -> T) -> T {
    let r = ranges(is_io).lock();
    f(&r.held[..r.count])
}
