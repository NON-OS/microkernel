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
//! `MkDataImportRead(handle, import_bytes, offset, len)` (FileSystem and StoreWrite):
//! bytes `offset..offset + len` of the plan plaintext import of
//! `import_bytes` bytes, which the drive writes straight into the caller
//! attached surface `handle` from its first byte, through a write-only lend
//! of the surface to the driver of the drive for this one call
//! (docs/kernel/tide-direct-read.md). Returns `len`. ENODEV when the kept
//! disk cannot be lent to or nothing confines it, when the read starts or
//! ends inside one of the logical blocks of the drive, or when the driver domain
//! holds too much from reads it did not answer: the caller then reads the
//! copying way, MkDataRead.

use super::super::errnos::{
    ERRNO_AGAIN, ERRNO_INVAL, ERRNO_IO, ERRNO_NODEV, ERRNO_NOENT, ERRNO_NOMEM, ERRNO_PERM,
};
use super::errno::errno;
use crate::fs::blockfs_volume::{direct_read, DirectError};
use crate::hardware::block_device::BlockDeviceError;
use crate::hardware::broker::dma::import::LendRefusal;

pub fn sys_data_import_read(handle: u64, import_bytes: u64, offset: u64, len: u64) -> i64 {
    // A local build or any rooted process reaches files through the file
    // service, below its root, and the disk plan is no tree under any root.
    if crate::process::current_is_local_build() || crate::process::current_is_rooted() {
        return ERRNO_PERM;
    }
    let Some(pid) = crate::process::current_pid() else { return ERRNO_PERM };
    let lender = crate::hardware::broker::holder_of(pid);
    match direct_read(lender, handle, import_bytes, offset, len) {
        Ok(n) => i64::try_from(n).unwrap_or(ERRNO_INVAL),
        Err(e) => errno_of(e),
    }
}

fn errno_of(e: DirectError) -> i64 {
    match e {
        DirectError::NoImport => ERRNO_NOENT,
        DirectError::Volume(v) => errno(v),
        DirectError::Bounds(_) => ERRNO_INVAL,
        DirectError::Lend(LendRefusal::NoDevice | LendRefusal::Unconfined) => ERRNO_NODEV,
        // The domain of the driver holds too much from unanswered reads: the
        // direct path waits on its restart, the copying one does not.
        DirectError::Lend(LendRefusal::Held) => ERRNO_NODEV,
        DirectError::Lend(LendRefusal::NotAttached | LendRefusal::NotWritable) => ERRNO_PERM,
        DirectError::Lend(LendRefusal::Size | LendRefusal::Short) => ERRNO_INVAL,
        DirectError::Lend(LendRefusal::Failed) => ERRNO_NOMEM,
        DirectError::NoLend | DirectError::Device(BlockDeviceError::Dead) => ERRNO_NODEV,
        DirectError::Device(BlockDeviceError::NotReady) => ERRNO_AGAIN,
        DirectError::Device(_) => ERRNO_IO,
    }
}
