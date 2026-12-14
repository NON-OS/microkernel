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

//! Which frames of a range a surface holds, live or orphaned: what
//! MkMprotect leaves alone. A view another process maps, or a surface page
//! the owner registered, is set by the registry; made writable here it
//! would let one process write frames another shows or reads.

use alloc::vec::Vec;

use crate::kernel_core::surface_registry::table::SLOTS;
use crate::smp::lock_responsive;

use super::gate::GATE;
use super::orphans::ORPHANS;

/// The frames of `range` (page-aligned frame addresses, sorted) that a
/// surface holds, sorted. Read under the pin gate, as a register reads
/// them (register_check.rs), so no surface is half made or half freed
/// meanwhile; only the frames found are copied, never every frame held. A
/// caller holding `busy::begin` over its range keeps any of its own pages
/// from being registered after this. None when there is no memory for the
/// answer, which is then not known. Each lock is taken the responsive
/// way, so a wait answers shootdowns and a long one is reported, in the
/// lock order: the space lock, BUSY, the paging manager, then GATE, SLOTS
/// and ORPHANS, the last two only under GATE.
pub fn held_among(range: &[u64]) -> Option<Vec<u64>> {
    let _gate = lock_responsive(&GATE);
    let slots = lock_responsive(&SLOTS);
    let orphans = lock_responsive(&ORPHANS);
    let live = slots.iter().flatten().flat_map(|s| s.frames.iter());
    let orphaned = orphans.iter().flat_map(|o| o.frames.iter());
    let mut held = Vec::new();
    for frame in live.chain(orphaned).map(|f| f.as_u64() & !0xFFF) {
        if range.binary_search(&frame).is_ok() {
            held.try_reserve(1).ok()?;
            held.push(frame);
        }
    }
    drop(orphans);
    drop(slots);
    held.sort_unstable();
    Some(held)
}
