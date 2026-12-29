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

//! `tool.linux.box`: the Linux box (userland/capsule_linux_box), started for
//! a caller that holds ProcessSpawn, with words that name a box first. The
//! box holds what its own signed manifest grants, the fewest rights a boxed
//! run needs, so it is the one tool outside the subset bound (bound.rs): its
//! caller needs no ForeignExec or FileSystem of its own to start it. The
//! box is a run of its caller, as any tool is, and ends with it.

use crate::syscall::microkernel::errnos::{ERRNO_EXIST, ERRNO_INVAL, ERRNO_PERM};

/// The name a caller starts the box by.
pub(super) const TOOL: &[u8] = b"tool.linux.box";

/// What a caller holds to start the box: ProcessSpawn in a development build,
/// every right there is, so no caller, in any other.
#[cfg(feature = "nonos-dev-attest")]
const fn caller_needs() -> u64 {
    crate::capabilities::Capability::ProcessSpawn.bit()
}
#[cfg(not(feature = "nonos-dev-attest"))]
const fn caller_needs() -> u64 {
    u64::MAX
}

pub(super) fn run(argv: &[u8]) -> Result<u32, i64> {
    // A build without the box, or no development build, has no tool of that name.
    if !cfg!(all(feature = "nonos-dev-attest", feature = "nonos-capsule-linux-box")) {
        return Err(crate::syscall::microkernel::errnos::ERRNO_NOENT);
    }
    let caller = crate::process::current_pid().ok_or(ERRNO_PERM)?;
    let held = crate::process::caps::bits(caller).ok_or(ERRNO_PERM)?;
    if held & caller_needs() != caller_needs() {
        let line = alloc::format!(
            "[CAP-DENY] tool: caller pid={caller} tool=tool.linux.box needs ProcessSpawn"
        );
        crate::sys::serial::cap_deny(&line);
        return Err(ERRNO_PERM);
    }
    let raw: alloc::vec::Vec<&[u8]> = argv.split(|&b| b == 0).collect();
    let words = super::box_words::box_words(&raw).ok_or(ERRNO_INVAL)?;
    // Past the install bound it is E2BIG, as for the `linux` command.
    if !crate::process::core::argv_bound::fits(&words) {
        return Err(crate::process::core::start_env::EnvRefused::TooBig.errno());
    }
    let pid = crate::userspace::capsule_linux_box::spawn_box(words).map_err(|e| {
        let line = alloc::format!("linux box spawn failed: {e:?}");
        crate::sys::boot_log::error(&line);
        let errno = super::linux_terminal::spawn_errno(&e);
        if errno == ERRNO_EXIST {
            super::runs::note_busy(TOOL);
        }
        errno
    })?;
    // The box ends with the program that started it: a run stopped by
    // Ctrl+C leaves no box behind to hold the box endpoint (runs.rs).
    super::runs::record("tool.linux.box", pid, caller);
    Ok(pid)
}
