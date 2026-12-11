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
//! Endpoints and notifications through the capability core. A handle names
//! a slot of the table of the calling process. A message is at most 64 bytes.
//! Every thread has its own IPC state: threads of one process block in
//! calls at once. Each call returns a negative errno on refusal: EPIPE when
//! a call was cancelled (the slot it waited through emptied, or the thread
//! that owed the reply ended), ETIMEDOUT when a wait ran out, EAGAIN when a
//! wait with no time to wait found nothing.

use crate::syscall::{call_raw, N_EP_CALL, N_EP_RECEIVE, N_EP_REPLY_RECEIVE, N_EP_SEND, N_NTF_SIGNAL, N_NTF_WAIT, N_OBJ_NEW};

/// The kind of an endpoint, for `object_new`.
pub const KIND_ENDPOINT: u8 = 3;
/// The kind of a notification, for `object_new`.
pub const KIND_NOTIFICATION: u8 = 4;
/// A timeout that waits until the call ends.
pub const FOREVER: u64 = u64::MAX;

/// A new endpoint or notification, its root capability in the empty `dst`.
pub fn object_new(kind: u8, dst: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_OBJ_NEW, [kind as u64, dst as u64, 0, 0, 0, 0]) }
}

/// What a receive was handed besides the bytes: its length, the sender
/// badge, and the slot a capability sent with it landed in (0 for none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EpReceived {
    pub len: usize,
    pub badge: u64,
    pub landed: u32,
}

/// Send `msg` through `ep`; returns once a receiver took it. A nonzero
/// `cap` goes along, to a receiver already waiting only (EAGAIN if none).
pub fn ep_send(ep: u32, msg: &[u8], cap: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_EP_SEND, [ep as u64, msg.as_ptr() as u64, msg.len() as u64, cap as u64, 0, 0]) }
}

/// Send `msg`, carrying `cap` as `ep_send` does, and wait for the reply
/// into `reply`; the length of the reply.
pub fn ep_call(ep: u32, msg: &[u8], reply: &mut [u8], cap: u32) -> i64 {
    let r = [ep as u64, msg.as_ptr() as u64, msg.len() as u64, reply.as_mut_ptr() as u64, reply.len() as u64, cap as u64];
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_EP_CALL, r) }
}

fn received(r: i64, info: [u64; 2]) -> Result<EpReceived, i64> {
    if r < 0 {
        return Err(r);
    }
    Ok(EpReceived { len: r as usize, badge: info[0], landed: info[1] as u32 })
}

/// Wait up to `timeout_ns` for a message into `buf`; a capability sent with
/// it lands in the empty slot `land` (0 takes none).
pub fn ep_receive(ep: u32, buf: &mut [u8], land: u32, timeout_ns: u64) -> Result<EpReceived, i64> {
    let mut info = [0u64, land as u64];
    let i = info.as_mut_ptr() as u64;
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    let r = unsafe { call_raw(N_EP_RECEIVE, [ep as u64, buf.as_mut_ptr() as u64, buf.len() as u64, i, timeout_ns, 0]) };
    received(r, info)
}

/// Answer the call taken with `msg`, then wait on `ep` for the next message
/// into `buf`, a capability landing in `land` as `ep_receive` does.
pub fn ep_reply_receive(ep: u32, msg: &[u8], buf: &mut [u8], land: u32) -> Result<EpReceived, i64> {
    let mut info = [0u64, land as u64];
    let i = info.as_mut_ptr() as u64;
    let a = [ep as u64, msg.as_ptr() as u64, msg.len() as u64, buf.as_mut_ptr() as u64, buf.len() as u64, i];
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    received(unsafe { call_raw(N_EP_REPLY_RECEIVE, a) }, info)
}

/// Answer the call taken with `msg`, without waiting for another.
pub fn ep_reply(msg: &[u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_EP_REPLY_RECEIVE, [0, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0]) }
}

/// OR `bits`, and the badge of the capability at `n`, into its notification.
pub fn ntf_signal(n: u32, bits: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_NTF_SIGNAL, [n as u64, bits, 0, 0, 0, 0]) }
}

/// Take and clear the pending bits of `n`, waiting up to `timeout_ns`.
pub fn ntf_wait(n: u32, timeout_ns: u64) -> Result<u64, i64> {
    let mut bits = 0u64;
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    let r = unsafe { call_raw(N_NTF_WAIT, [n as u64, timeout_ns, &mut bits as *mut u64 as u64, 0, 0, 0]) };
    if r < 0 {
        return Err(r);
    }
    Ok(bits)
}
