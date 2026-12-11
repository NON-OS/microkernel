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
//! One thread of a process is inside an endpoint call at a time; another
//! gets EBUSY. Each call returns a negative errno on refusal: EPIPE when a
//! call was cancelled (its capability revoked, or the process that owed
//! the reply ended), ETIMEDOUT when a wait ran out, EAGAIN when a wait with
//! no time to wait found nothing.

use crate::syscall::{call_raw, N_EP_CALL, N_EP_RECEIVE, N_EP_REPLY_RECEIVE, N_EP_SEND, N_NTF_SIGNAL, N_NTF_WAIT, N_OBJ_NEW};

/// The kind of an endpoint, for `object_new`.
pub const KIND_ENDPOINT: u8 = 3;
/// The kind of a notification, for `object_new`.
pub const KIND_NOTIFICATION: u8 = 4;
/// A timeout that waits until the call ends.
pub const FOREVER: u64 = u64::MAX;

/// A new endpoint or notification, its root capability in the empty `dst`.
pub fn object_new(kind: u8, dst: u32) -> i64 {
    call_raw(N_OBJ_NEW, [kind as u64, dst as u64, 0, 0, 0, 0])
}

/// Send `msg` through `ep`; returns once a receiver took it.
pub fn ep_send(ep: u32, msg: &[u8]) -> i64 {
    call_raw(N_EP_SEND, [ep as u64, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0])
}

/// Send `msg` and wait for the reply into `reply`; the length of the reply.
pub fn ep_call(ep: u32, msg: &[u8], reply: &mut [u8]) -> i64 {
    let r = [ep as u64, msg.as_ptr() as u64, msg.len() as u64, reply.as_mut_ptr() as u64, reply.len() as u64, 0];
    call_raw(N_EP_CALL, r)
}

/// Wait up to `timeout_ns` for a message into `buf`; its length and the
/// the badge of the sender.
pub fn ep_receive(ep: u32, buf: &mut [u8], timeout_ns: u64) -> Result<(usize, u64), i64> {
    let mut badge = 0u64;
    let info = &mut badge as *mut u64 as u64;
    let r = call_raw(N_EP_RECEIVE, [ep as u64, buf.as_mut_ptr() as u64, buf.len() as u64, info, timeout_ns, 0]);
    if r < 0 {
        return Err(r);
    }
    Ok((r as usize, badge))
}

/// Answer the call taken with `msg`, then wait on `ep` for the next
/// message into `buf`: its length and badge.
pub fn ep_reply_receive(ep: u32, msg: &[u8], buf: &mut [u8]) -> Result<(usize, u64), i64> {
    let mut badge = 0u64;
    let info = &mut badge as *mut u64 as u64;
    let a = [ep as u64, msg.as_ptr() as u64, msg.len() as u64, buf.as_mut_ptr() as u64, buf.len() as u64, info];
    let r = call_raw(N_EP_REPLY_RECEIVE, a);
    if r < 0 {
        return Err(r);
    }
    Ok((r as usize, badge))
}

/// Answer the call taken with `msg`, without waiting for another.
pub fn ep_reply(msg: &[u8]) -> i64 {
    call_raw(N_EP_REPLY_RECEIVE, [0, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0])
}

/// OR `bits` into the notification at `n`.
pub fn ntf_signal(n: u32, bits: u64) -> i64 {
    call_raw(N_NTF_SIGNAL, [n as u64, bits, 0, 0, 0, 0])
}

/// Take and clear the pending bits of `n`, waiting up to `timeout_ns`.
pub fn ntf_wait(n: u32, timeout_ns: u64) -> Result<u64, i64> {
    let mut bits = 0u64;
    let r = call_raw(N_NTF_WAIT, [n as u64, timeout_ns, &mut bits as *mut u64 as u64, 0, 0, 0]);
    if r < 0 {
        return Err(r);
    }
    Ok(bits)
}
