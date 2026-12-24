// NONOS Operating System (AGPL-3.0-or-later)
//! The microkernel calls whose buffers are taken fallibly, as they ship:
//! the payload of an IPC send, the bounce of a data read and MkStoreRead.
#[path = "../../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;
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
