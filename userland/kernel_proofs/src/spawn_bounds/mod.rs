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

/*
 * How far one program may go starting others (MkProcSpawn): 64 children
 * alive at once, 4 for a tool, and 16 ancestors deep. The bounds are
 * included by path from the kernel; tests.rs holds them, including a child
 * whose parent ends first, so no count is left behind, and tool_tests.rs
 * the allowance of a tool and the pid it is read of. pending_tests.rs
 * and pending_threads_tests.rs hold the place a spawn takes under the lock
 * of its count, so two threads of one parent never pass on one count;
 * teardown_tests.rs the places a killed spawn leaves, given back by the
 * teardown of its thread, and place_glue_tests.rs the line and the hooks.
 * kept_tests.rs and kept_threads_tests.rs ask the place again at the
 * install, so a killed thread that runs on never starts a child past the
 * bound; kept_glue_tests.rs where every spawn form asks it. first_tests.rs
 * the first answer of every form: EPERM for a caller whose process is gone.
 */

#[cfg(test)]
#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs"]
pub(crate) mod child_bounds;
#[cfg(test)]
#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_kept.rs"]
pub(crate) mod child_kept;
#[cfg(test)]
#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_pending.rs"]
pub(crate) mod child_pending;
#[cfg(test)]
#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_place.rs"]
pub(crate) mod child_place;
#[cfg(test)]
#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_refused.rs"]
pub(crate) mod child_refused;
#[cfg(test)]
mod cores_tests;
#[cfg(test)]
mod first_tests;
#[cfg(test)]
mod kept_glue_tests;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod kept_threads_tests;
#[cfg(test)]
mod pending_tests;
#[cfg(test)]
mod pending_threads_tests;
#[cfg(test)]
mod place_glue_tests;
#[cfg(test)]
mod teardown_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tool_tests;
