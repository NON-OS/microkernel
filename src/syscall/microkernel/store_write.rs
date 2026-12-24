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

//! Kernel broker for runtime capsule-store persistence. Fail-closed on
//! `Capability::StoreWrite`; writes are scoped to `lba >= STORE_BASE_LBA`
//! so blockfs's 0..256 header ring is unreachable, and must end below the
//! disk plan, so the plan and the sealed data volume past it are too. On a
//! boot that keeps nothing, only a write that erases passes, and none at all
//! where kernel setup says to keep nothing (`zerostate::keep`).

use core::sync::atomic::{AtomicBool, Ordering};

use super::errnos::{ERRNO_ACCES, ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};
use crate::hardware::block_device::BlockDeviceError;

const STORE_BASE_LBA: u64 = 256;
const SECTOR: usize = 512;
const MAX_LEN: usize = 8192;

pub fn sys_store_write(lba: u64, user_ptr: u64, len: u64) -> i64 {
    if !crate::syscall::caps::current_caps_or_default().can_store_write() {
        return ERRNO_PERM;
    }
    if user_ptr == 0 || len == 0 || lba < STORE_BASE_LBA {
        return ERRNO_INVAL;
    }
    let len = len as usize;
    if len > MAX_LEN || len % SECTOR != 0 {
        return ERRNO_INVAL;
    }
    if lba.saturating_add((len / SECTOR) as u64) > crate::fs::blockfs_volume::PLAN_LBA {
        crate::sys::serial::print(b"[STORE-WR] refused: past the store, into the disk plan\n");
        return ERRNO_PERM;
    }
    if crate::usercopy::validate_user_read(user_ptr, len).is_err() {
        return ERRNO_FAULT;
    }
    let mut buf = [0u8; MAX_LEN];
    if crate::usercopy::copy_from_user(user_ptr, &mut buf[..len]).is_err() {
        return ERRNO_FAULT;
    }
    /* The disk is kept first, with its verdict (block_device/boot_keep.rs):
     * one whose store is not the copy has set the copy aside before the copy
     * can take a write meant for another store, and a boot disk failed for
     * the boot takes no write at all. A head that could not be read keeps
     * nothing and is asked again: zerostate judges such a write as before. */
    let _ = crate::hardware::block_device::selected();
    if crate::hardware::block_device::failed_for_boot() {
        refused_failed();
        return super::store_errno::store_errno(BlockDeviceError::DeviceFailure);
    }
    /* Judged on the disk just chosen: a boot that keeps nothing may erase. */
    if !crate::security::zerostate::store_write_allowed(lba, &buf[..len]) {
        return ERRNO_ACCES;
    }
    let table = super::store_order::in_table(lba, (len / SECTOR) as u64);
    if let Err(e) = ordered(table) {
        crate::sys::serial::print(b"[STORE-WR] err: flush\n");
        return super::store_errno::store_errno(e);
    }
    match crate::hardware::block_device::write_store(lba, &buf[..len]) {
        Ok(()) => {
            crate::hardware::block_device::store_copy::wrote(lba, &buf[..len]);
            if let Err(e) = ordered(table) {
                crate::sys::serial::print(b"[STORE-WR] err: flush\n");
                return super::store_errno::store_errno(e);
            }
            crate::sys::serial::print(b"[STORE-WR] ok\n");
            len as i64
        }
        Err(e) => {
            crate::sys::serial::print(b"[STORE-WR] err\n");
            super::store_errno::store_errno(e)
        }
    }
}

/// A flush of the disk when `table` (store_order.rs). Every driver answers
/// a flush done when its disk has no write cache to empty (virtio-blk without
/// VIRTIO_BLK_F_FLUSH, a USB disk that refuses SYNCHRONIZE CACHE), so a flush
/// that fails is a disk that may not have the table down, and the write fails.
fn ordered(table: bool) -> Result<(), BlockDeviceError> {
    if !table {
        return Ok(());
    }
    crate::hardware::block_device::flush()
}

/// Said once a boot: every later write is refused the same way.
fn refused_failed() {
    static TOLD: AtomicBool = AtomicBool::new(false);
    if !TOLD.swap(true, Ordering::Relaxed) {
        crate::sys::serial::print(b"[STORE-WR] refused: the boot disk is failed for this boot\n");
    }
}
