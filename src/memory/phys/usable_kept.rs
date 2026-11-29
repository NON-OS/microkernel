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

//! The boot map's RAM, every region not reserved, unusable, NVS, MMIO or PAL
//! code, the loader's and firmware's own included: an RMRR over
//! the kernel image is as much RAM as one over memory the allocator hands out.

use spin::RwLock;

use super::usable_runs::Runs;

/// Written once at boot, read by every copy to or from user memory, so a
/// reader never waits on another reader.
static KEPT: RwLock<Runs> = RwLock::new(Runs::EMPTY);

/// Keep `sorted`, the boot map's RAM regions ordered by start.
pub fn keep(sorted: &[(u64, u64)]) {
    let mut kept = KEPT.write();
    for &(start, end) in sorted {
        kept.add(start, end);
    }
}

/// Whether `[start, end)` shares a byte with usable RAM, or might: before
/// the map was kept, or past the room kept, the answer is yes.
pub fn touches_usable(start: u64, end: u64) -> bool {
    let kept = KEPT.read();
    kept.len == 0 || kept.touches(start, end)
}

/// Whether every byte of `[start, end)` is RAM, so the kernel may read and
/// write it through the directmap. Before the map was kept (the kernel's
/// own copies during early boot, before any process exists) and past the
/// room kept, the answer is yes (usable_runs.rs `covers`).
pub fn covers_ram(start: u64, end: u64) -> bool {
    let kept = KEPT.read();
    kept.len == 0 || kept.covers(start, end)
}
