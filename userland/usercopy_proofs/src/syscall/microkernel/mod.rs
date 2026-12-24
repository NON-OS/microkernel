// NONOS Operating System (AGPL-3.0-or-later)
//! The microkernel calls whose buffers are taken fallibly, as they ship.
#[path = "../../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;
#[path = "../../../../../src/syscall/microkernel/ipc/payload_in.rs"]
mod payload_in;

pub mod data;

use crate::ipc::nonos_channel::Payload;

/// The payload of an IPC send, reply or answer as the kernel copies it in.
pub fn ipc_copy_in(buf: u64, len: usize) -> Result<Payload, i64> {
    payload_in::copy_in(buf, len)
}
