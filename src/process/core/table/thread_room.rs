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

//! How many threads may live at once (NKA-2026-011).
//!
//! MkThreadSpawn needs only IPC, and nothing counted what it made: a capsule
//! spawned threads until the kernel heap ran out, and an allocation the
//! kernel cannot fail halted the machine. A thread is refused EAGAIN, before
//! any of it is built, when its group already has MAX_GROUP_THREADS tasks
//! alive, when the machine has MAX_TASKS, or when the free bytes of the heap are
//! under its floor plus what a thread holds of the heap. Pure, so
//! kernel_proofs holds it.

/// Tasks one thread group may have alive: the Linux personality family
/// bound, which no capsule of the base system comes near.
pub(crate) const MAX_GROUP_THREADS: usize = 512;
/// Tasks the machine may have alive, processes and threads together.
pub(crate) const MAX_TASKS: usize = 4096;
/// The kernel heap one thread holds, more than it measures (a 12 kB block,
/// its inbox and its names), so the floor is never reached through threads.
pub(crate) const THREAD_HEAP: usize = 64 * 1024;

/// Whether a thread may be made in a group with `group` tasks alive, on a
/// machine with `all`, with `free` heap bytes and `floor` to keep.
pub(crate) fn has_thread_room(group: usize, all: usize, free: usize, floor: usize) -> bool {
    group < MAX_GROUP_THREADS
        && all < MAX_TASKS
        && floor.checked_add(THREAD_HEAP).is_some_and(|need| free >= need)
}
