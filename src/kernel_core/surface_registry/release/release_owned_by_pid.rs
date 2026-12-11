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

//! `release_owned_by_pid`: frees every slot a pid registered, bumping each
//! generation, forgets its own attach records, revokes shares to and from
//! it and clears its closing marks; returns the count.

use crate::kernel_core::surface_registry::table::{bump_generation, SLOTS};
use crate::kernel_core::surface_registry::types::{encode_handle, SLOT_CAP};

pub fn release_owned_by_pid(pid: u32) -> u32 {
    let mut handles = [0u64; SLOT_CAP];
    let mut count = 0usize;
    {
        let mut slots = SLOTS.lock();
        for (idx, entry) in slots.iter_mut().enumerate() {
            let Some(slot) = entry.as_ref() else {
                continue;
            };
            if slot.owner_pid != pid {
                continue;
            }
            handles[count] = encode_handle(idx as u32, slot.epoch);
            count += 1;
            *entry = None;
            bump_generation(idx);
        }
    }
    // The record of Only the project goes. Another holder stays until it
    // releases the surface, so its release is still allowed and still
    // unmaps its view before the orphaned frames are freed.
    for handle in handles.iter().take(count) {
        let _ = super::super::attach_map::forget(pid, *handle);
        // No receiver attaches it again.
        super::super::share::revoke(*handle);
    }
    // As a receiver, it named the surface of nobody to a later holder of its pid.
    super::super::share::revoke_pid(pid);
    // The slots are gone: the closing marks of the exit have nothing left to hold.
    super::super::pin::closing::forget_exited(pid);
    count as u32
}
