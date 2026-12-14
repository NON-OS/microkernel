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

//! The three enrol operations of MkWorkbenchConsent, which the kernel takes
//! from the store alone (src/syscall/microkernel/workbench_consent/enrol.rs):
//! ASK_ENROL with the record the Terminal checked and the app name, which
//! puts the release root on the strip; APPLY_ENROL, which collects the
//! answer; WITHDRAW_ENROL. Raw calls, as the keyring makes its own.

use nonos_libc::syscall_raw;
use nonos_terminal_start::RECORD_LEN;

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const WORKBENCH_CONSENT: i64 = tag4(b"MWBC");
pub const ASK_ENROL: u64 = 10;
pub const APPLY_ENROL: u64 = 11;
pub const WITHDRAW_ENROL: u64 = 12;

/// The sealed list of release roots APPLY_ENROL writes once enrolled (the
/// kernel SEALED_LEN). The keyring reads the kept list from the kernel
/// itself (READ_SEALED); the copy written here is not kept.
pub const SEALED_LEN: usize = 17 + 12 * 81 + 32;

/// The ticket of the ask, or the kernel errno.
pub fn ask(record: &[u8; RECORD_LEN], name: &[u8]) -> i64 {
    let (r, n, len) = (record.as_ptr() as u64, name.as_ptr() as u64, name.len() as u64);
    // SAFETY: the kernel reads RECORD_LEN bytes at `r` and `len` bytes at `n`,
    // both borrowed for the call, and writes nothing here.
    unsafe { syscall_raw(WORKBENCH_CONSENT, [ASK_ENROL, r, n, len, 0, 0]) }
}

/// 1 or 0 once enrolled, else the kernel errno (EINPROGRESS while the
/// strip waits for the person).
pub fn apply(ticket: u64) -> i64 {
    let mut out = [0u8; SEALED_LEN];
    let o = out.as_mut_ptr() as u64;
    // SAFETY: the kernel writes at most SEALED_LEN bytes at `o`, a buffer of
    // that length borrowed for the call.
    unsafe { syscall_raw(WORKBENCH_CONSENT, [APPLY_ENROL, ticket, o, 0, 0, 0]) }
}

pub fn withdraw(ticket: u64) -> i64 {
    // SAFETY: the kernel reads no memory of this process for a withdrawal.
    unsafe { syscall_raw(WORKBENCH_CONSENT, [WITHDRAW_ENROL, ticket, 0, 0, 0, 0]) }
}
