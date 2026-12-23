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

//! The calls std makes for a process, their numbers and refusals, and the request MkProcSpawn
//! reads.

use crate::io;

pub(super) const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

pub(super) const N_MK_PROC_SPAWN: i64 = tag4(b"MSPN");

pub(super) const N_MK_PROC_OUTPUT: i64 = tag4(b"MOUT");

pub(super) const N_MK_PROC_ERROR: i64 = tag4(b"MERR");

pub(super) const N_MK_PROC_INPUT: i64 = tag4(b"MPIN");

pub(super) const N_MK_WAIT: i64 = tag4(b"MWAT");

pub(super) const N_MK_KILL: i64 = tag4(b"MKIL");

pub(super) const N_MK_PID_ALIVE: i64 = tag4(b"MPAL");

pub(super) const N_MK_YIELD: i64 = tag4(b"MYLD");

pub(super) const N_MK_CAP_CHECK: i64 = tag4(b"MCCK");

pub(super) const N_MK_GETPID: i64 = tag4(b"MGPD");

/// Capability::ProcessSpawn.
pub(super) const PROCESS_SPAWN: u64 = 1 << 44;

pub(super) const EPERM: i64 = -1;

pub(super) const E2BIG: i64 = -7;

pub(super) const ETIMEDOUT: i64 = -110;

pub(super) const ECHILD: i64 = -10;

pub(super) const EBUSY: i64 = -16;

pub(super) const SIGKILL: u64 = 9;

pub(super) fn trap(n: i64, a: u64, b: u64, c: u64) -> i64 {
    unsafe { crate::sys::pal::trap::trap(n, a, b, c, 0, 0, 0) }
}

pub(super) fn pause() {
    trap(N_MK_YIELD, 0, 0, 0);
}

// Whether this process holds ProcessSpawn. Asked before MkProcSpawn, because
// a capsule that makes a call its signed manifest does not declare is ended,
// and a program without the bit should see EPERM from spawn, the
// way a refused fork reads elsewhere, not die.
pub(super) fn holds_spawn() -> bool {
    let pid = trap(N_MK_GETPID, 0, 0, 0);
    pid > 0 && trap(N_MK_CAP_CHECK, pid as u64, PROCESS_SPAWN, 0) == 1
}

// The most a call may answer as an errno (abi/syscalls.toml errno_range).
const ERRNO_MAX: i32 = 4095;

// A kernel errno is the Linux one (abi/syscalls.toml [errors]), so it is the
// raw OS error, as execve and posix_spawn give theirs: raw_os_error reads
// it, and its kind and words are those of Linux. A code past the errno
// range is no errno, and says `what`.
pub(super) fn errno(rc: i64, what: &'static str) -> io::Error {
    match rc.checked_neg().map(i32::try_from) {
        Some(Ok(n @ 1..=ERRNO_MAX)) => io::Error::from_raw_os_error(n),
        _ => io::Error::other(what),
    }
}

// What std refuses beside a call, as the errno the kernel answers for it:
// EPERM without ProcessSpawn, as the gate of MkProcSpawn does (its caps in
// abi/syscalls.toml), E2BIG past the start header limit, and ECHILD for a
// wait on no child, which execve, posix_spawn and waitpid give alike.
pub(super) fn refusal(rc: i64) -> io::Error {
    errno(rc, "no errno")
}

#[repr(C)]
pub(super) struct SpawnRequest {
    pub(super) elf_ptr: u64,
    pub(super) cert_ptr: u64,
    pub(super) manifest_ptr: u64,
    pub(super) trailer_ptr: u64,
    pub(super) requested_caps: u64,
    pub(super) args_ptr: u64,
    pub(super) elf_len: u32,
    pub(super) cert_len: u32,
    pub(super) manifest_len: u32,
    pub(super) trailer_len: u32,
    pub(super) args_len: u32,
    pub(super) reserved: u32,
}
