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

//! The sectors of the package store, on the disk the kernel keeps NONOS on.

use crate::syscall::{
    call_raw, N_MK_DATA_HANDOVER, N_MK_KEEPING, N_MK_STORE_READ, N_MK_STORE_WRITE,
};

/// Read `len` bytes (whole sectors, at most 32 KiB) from `lba` into `buf`.
/// Returns the bytes read, or a negative errno.
pub fn mk_store_read(lba: u64, buf: *mut u8, len: usize) -> i64 {
    if buf.is_null() || len == 0 {
        return -22;
    }
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_STORE_READ, [lba, buf as u64, len as u64, 0, 0, 0]) }
}

/// Write `len` bytes (whole sectors) from `buf` at `lba`.
/// Returns the bytes written, or a negative errno.
pub fn mk_store_write(lba: u64, buf: *const u8, len: usize) -> i64 {
    if buf.is_null() || len == 0 {
        return -22;
    }
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_STORE_WRITE, [lba, buf as u64, len as u64, 0, 0, 0]) }
}

/// Whether this boot keeps what is written: false until the person chose a
/// mode that keeps, and false on a kernel that does not know the call.
pub fn mk_keeping() -> bool {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    (unsafe { call_raw(N_MK_KEEPING, [0; 6]) }) == 1
}

/// The same answer, or `None` when the call was refused, for a program that
/// must not show silence as "nothing is kept".
pub fn keeping() -> Option<bool> {
    // SAFETY: the call takes no pointer and touches no memory of the caller.
    match unsafe { call_raw(N_MK_KEEPING, [KEEPING, 0, 0, 0, 0, 0]) } {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// What `keeping` and `mk_boot_disk` ask `MkKeeping`; the kernel names them
/// the same.
const KEEPING: u64 = 0;
const KEEPING_DISK: u64 = 1;

/// Where the boot disk rule stands: version, state, why saving is off, zero.
/// Needs SpawnWindow. A negative errno when refused.
pub fn mk_boot_disk() -> Result<[u8; 4], i64> {
    // SAFETY: the call takes no pointer and touches no memory of the caller.
    let got = unsafe { call_raw(N_MK_KEEPING, [KEEPING_DISK, 0, 0, 0, 0, 0]) };
    u32::try_from(got).map(u32::to_le_bytes).map_err(|_| got)
}

/// Prepare the data volume of this disk for an update: its key sealed once more,
/// for one boot, so the bootloader of the next release opens it. Needs StoreWrite
/// and FileSystem. 0 once written; ENOTSUP this boot keeps nothing, EAGAIN
/// not open yet, EALREADY a passphrase keys it, ENOENT made for one kernel,
/// EACCES this boot not approved, EIO the disk did not take it.
pub fn mk_data_handover() -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_HANDOVER, [0; 6]) }
}
