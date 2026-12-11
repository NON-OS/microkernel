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

//! The machine data volume, by names of a slash and 1 to 63 [A-Za-z0-9._-]; errnos negative.

use crate::syscall::{
    call_raw, N_MK_DATA_IMPORT, N_MK_DATA_IMPORT_READ, N_MK_DATA_PASSPHRASE, N_MK_DATA_READ,
    N_MK_DATA_STAT, N_MK_DRIVE_PROOF, N_MK_DRIVE_READ,
};

/// Import the file of the disk plan as `name`, kept only if it is `bytes` long
/// and its SHA-256 is `sha256`. Needs StoreWrite and FileSystem. Its size.
pub fn mk_data_import(name: &[u8], sha256: &[u8; 32], bytes: u64) -> i64 {
    let (p, n) = (name.as_ptr() as u64, name.len() as u64);
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_IMPORT, [p, n, sha256.as_ptr() as u64, bytes, 0, 0]) }
}

/// The size of `name`. Needs FileSystem.
pub fn mk_data_stat(name: &[u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_STAT, [name.as_ptr() as u64, name.len() as u64, 0, 0, 0, 0]) }
}

/// Read up to `buf.len()` bytes, at most 4 MiB, of `name` from `offset`.
/// Needs FileSystem. The bytes read, 0 at the end.
pub fn mk_data_read(name: &[u8], offset: u64, buf: &mut [u8]) -> i64 {
    let (p, n) = (name.as_ptr() as u64, name.len() as u64);
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_READ, [p, n, offset, buf.as_mut_ptr() as u64, buf.len() as u64, 0]) }
}

/// `mk_data_read` into the guest `pid` the caller supervises, at `addr` there;
/// EFAULT when the guest has no page at `addr`, EPERM when `pid` is not its guest.
pub fn mk_data_read_peer(name: &[u8], offset: u64, pid: u32, addr: u64, len: u64) -> i64 {
    let (p, n) = (name.as_ptr() as u64, name.len() as u64);
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_READ, [p, n, offset, addr, len, pid as u64]) }
}

/// Bytes `offset..offset + len` of the disk plan plaintext import that is
/// `import_bytes` long, written by the drive straight into the caller
/// attached surface `handle` from its first byte (Tide direct reads).
/// Needs FileSystem. `len`; ENODEV when the kept disk cannot be lent to or
/// no IOMMU confines it (read with `mk_data_read` then), ENOENT with no one
/// import of that length, EINVAL off a sector or past the surface.
pub fn mk_data_import_read(handle: u64, import_bytes: u64, offset: u64, len: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_IMPORT_READ, [handle, import_bytes, offset, len, 0, 0]) }
}

/// Read `buf.len()` bytes, whole sectors and at most 32 KiB, from sector
/// `lba` of the read-only data drive of `role` (1 packages, 2 models).
/// Needs the right of that role (DrivePackages, DriveModels); no handle, so any
/// thread may call it. Its length; ENODEV with no drive of that role,
/// EINVAL off a sector, over 32 KiB or past the drive, EPERM without the
/// right. The bytes are those of the drive: check each chunk against its tree.
pub fn mk_drive_read(role: u64, lba: u64, buf: &mut [u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DRIVE_READ, [role, lba, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0]) }
}

/// MkDriveProof: the packages drive file at `path`, every chunk checked
/// by the kernel, proved to be `image`. `out`: the proof digest, the drive
/// serial, the file size and the class of the image (0 release, 1 dev).
pub fn mk_drive_proof(path: &[u8], image: &[u8], out: &mut [u8; 56]) -> i64 {
    let (p, i) = (path.as_ptr() as u64, image.as_ptr() as u64);
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DRIVE_PROOF, [1, p, path.len() as u64, i, image.len() as u64, out.as_mut_ptr() as u64]) }
}

/// Key the data volume with `passphrase`, 1 to 256 bytes (8 to `create` one over a ring never
/// written). Needs StoreWrite and FileSystem. 0; EACCES wrong, ENOENT not passphrase keyed,
/// EEXIST create over a volume, EBUSY one open, EAGAIN no disk chosen yet.
pub fn mk_data_volume_passphrase(create: bool, passphrase: &[u8]) -> i64 {
    let (p, n) = (passphrase.as_ptr() as u64, passphrase.len() as u64);
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_PASSPHRASE, [create as u64, p, n, 0, 0, 0]) }
}

mod feed;
pub use feed::{mk_data_feed, mk_data_feed_begin, mk_data_feed_end, mk_data_remove};
