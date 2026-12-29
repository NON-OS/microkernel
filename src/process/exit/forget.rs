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

//! What a torn-down thread is forgotten by once it is a zombie: every
//! futex queue it waited on (L77e), any surface release fence, its thread
//! redirect state, its toolchain reader mark and hash claim, and what a
//! spawn of it held across a yield: a thread killed while its spawn yields
//! never runs the drop that gives those back (capsule_load/held_bytes.rs,
//! capsule_load/copied.rs, from_vfs/load/child_pending.rs).

use crate::process::core::Pid;

pub(super) fn forget(pid: Pid) {
    crate::syscall::microkernel::futex::forget(pid);
    crate::kernel_core::surface_registry::forget_fence_waiter(pid);
    // Its redirect mark and kept context; and, for the leader of a group, whose
    // id the handler of the group is kept under, that handler.
    crate::process::redirect::forget_thread(pid);
    crate::process::redirect::forget_process(pid);
    // After the zombie state, under no lock: a reserve that saw it alive
    // took its place before this runs, and one after it refuses.
    crate::syscall::microkernel::capsule_load::give_back(pid);
    crate::syscall::microkernel::capsule_load::forget_copies(pid);
    crate::kernel_core::process_spawn::capsule_spawn::give_back_places(pid);
    // The toolchain reader mark of a vfs capsule that died, and the claim
    // of a thread killed while it read the hashes of a bundle.
    crate::fs::toolchains::forget_reader(pid);
    crate::fs::toolchains::forget_claims(pid);
    // Its place in the mmap accounting, with the unmaps no line said.
    crate::syscall::microkernel::memory::forget_unmaps(pid);
}
