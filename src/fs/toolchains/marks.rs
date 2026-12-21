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

//! Who may read the bundles (adr/0024): the vfs capsule by the mark the
//! kernel sets for the one pid it spawned last, and the disk installers by
//! their own check. The spawn writes the mark before the pid first runs
//! (runner/install/tool_finish.rs); a respawn moves it to the new pid; the
//! death of the pid (exit/forget.rs) and its reuse (exit/purge.rs) clear
//! it. No capsule loaded by `MkCapsuleLoad` gets one.

use core::sync::atomic::{AtomicU32, Ordering};

use super::rule::{mark_after, may_read};
use crate::process::core::PROCESS_TABLE;

/// The pid `spawn_vfs_capsule` started last; 0 for none. One pid, stored
/// only by `mark_vfs` and `forget_reader`.
static VFS_READER: AtomicU32 = AtomicU32::new(0);

/// The kernel spawned the vfs capsule as `pid`; a respawn replaces the mark.
pub(crate) fn mark_vfs(pid: u32) {
    VFS_READER.store(pid, Ordering::SeqCst);
}

/// The pid died, or was handed to a new process: the mark of the old one
/// goes. Runs at reap and at purge.
pub(crate) fn forget_reader(pid: u32) {
    let _ =
        VFS_READER.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |m| Some(mark_after(m, pid)));
}

/// Whether `caller`, the thread group leader of the calling thread, may
/// read the bundles. The mark, the system tier and the installer identity
/// are each asked of that same leader pid: the pid the spawn recorded.
pub(super) fn reader(caller: u32) -> bool {
    let vfs = VFS_READER.load(Ordering::SeqCst);
    let alive = vfs != 0 && PROCESS_TABLE.find_by_pid(vfs).is_some();
    let system = crate::process::core::spawn_tier::is_system(caller);
    let installer =
        system && crate::userspace::capsule_install::installer_measurement(caller).is_some();
    may_read(caller, vfs, alive, system, installer)
}
