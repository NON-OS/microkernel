// NONOS Operating System (AGPL-3.0-or-later)
//! The microkernel calls whose buffers are taken fallibly, as they ship:
//! the payload of an IPC send, the bounce of a data read, MkStoreRead,
//! MkDriveRead, and the image digest and copy local_image gives the local
//! sign, verify and grant calls.
#[path = "../../../../../src/syscall/microkernel/drive_read.rs"]
mod drive_read;
#[path = "../../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;
/// local_image as it ships, its digest/ beside it.
#[path = "../../../../../src/syscall/microkernel"]
pub mod image {
    mod local_image;

    /// The BLAKE3 of `len` bytes from `ptr`, read in chunks of at most 1 MiB.
    pub fn digest_in(ptr: u64, len: u64) -> Result<[u8; 32], i64> {
        local_image::digest_in(ptr, len)
    }

    /// `len` bytes from `ptr`, at most `cap`.
    pub fn copy_in(ptr: u64, len: u64, cap: usize) -> Result<alloc::vec::Vec<u8>, i64> {
        local_image::copy_in(ptr, len, cap)
    }

    /// Whether `caps` asks only for bits the caller holds.
    pub fn within_own_authority(caps: u64) -> bool {
        local_image::within_own_authority(caps)
    }
}
#[path = "../../../../../src/syscall/microkernel/ipc/payload_in.rs"]
mod payload_in;
#[path = "../../../../../src/syscall/microkernel/refusal_tally.rs"]
mod refusal_tally;
#[path = "../../../../../src/syscall/microkernel/store_errno.rs"]
mod store_errno;
#[path = "../../../../../src/syscall/microkernel/store_read.rs"]
mod store_read;

pub mod data;

use crate::ipc::nonos_channel::Payload;

/// The payload of an IPC send, reply or answer as the kernel copies it in.
pub fn ipc_copy_in(buf: u64, len: usize) -> Result<Payload, i64> {
    payload_in::copy_in(buf, len)
}

/// MkStoreRead of the sectors from `lba`, `len` bytes, into `user_ptr`.
pub fn store_read(lba: u64, user_ptr: u64, len: u64) -> i64 {
    store_read::sys_store_read(lba, user_ptr, len)
}

/// MkDriveRead of `len` bytes from sector `lba` of the drive of `role`.
pub fn drive_read(role: u64, lba: u64, user_ptr: u64, len: u64) -> i64 {
    drive_read::sys_drive_read(role, lba, user_ptr, len)
}
