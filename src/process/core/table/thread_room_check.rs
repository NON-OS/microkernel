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

//! `room_for_thread`: admits one more thread for a group only when group
//! and total task counts and free heap above `USER_MAP_FLOOR` allow;
//! refusals carry `NO_THREAD_ROOM`, answered EAGAIN.

use core::sync::atomic::Ordering;

use super::super::pcb::ProcessControlBlock;
use super::thread_room::has_thread_room;
use super::types::{ProcessTable, PROCESS_TABLE};

/// What a thread refused for want of room is told; MkThreadSpawn answers it
/// EAGAIN, not ENOMEM.
pub const NO_THREAD_ROOM: &str = "no room for another thread";

impl ProcessTable {
    /// Tasks alive in thread group `tgid`, and in all.
    fn tasks_alive(&self, tgid: u32) -> (usize, usize) {
        let table = self.inner.read();
        let group = table.iter().filter(|p| p.tgid.load(Ordering::Relaxed) == tgid).count();
        (group, table.len())
    }
}

/// Ok when `parent` group may have one more thread (thread_room.rs).
pub(super) fn room_for_thread(parent: &ProcessControlBlock) -> Result<(), &'static str> {
    let (group, all) = PROCESS_TABLE.tasks_alive(parent.tgid.load(Ordering::Relaxed));
    let free = crate::memory::heap::get_allocator().free_bytes();
    let floor = crate::memory::heap::constants::USER_MAP_FLOOR;
    if has_thread_room(group, all, free, floor) {
        Ok(())
    } else {
        Err(NO_THREAD_ROOM)
    }
}
