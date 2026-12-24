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

//! IPC over borrowed slices: what the raw-pointer wrappers beside it do,
//! with each buffer a slice whose pointer and length go to the kernel
//! together, so no caller can name memory it does not hold. These are the
//! calls capsules move to before those wrappers become unsafe
//! (docs/security/holes.md, H-57).

use super::super::syscall::{
    call_raw, N_MK_IPC_CALL, N_MK_IPC_REPLY, N_MK_IPC_REPLY_TO, N_MK_IPC_SEND, N_MK_IPC_SEND_TO_PID,
};

/// Send `msg` to `endpoint`, as `mk_ipc_send`.
pub fn ipc_send(endpoint: u64, msg: &[u8]) -> i64 {
    // SAFETY: `msg` is borrowed for the call, and its pointer goes with its
    // own length; the kernel only reads it.
    unsafe { call_raw(N_MK_IPC_SEND, [endpoint, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0]) }
}

/// Send `msg` to process `pid`, as `mk_ipc_send_to_pid`.
pub fn ipc_send_to_pid(pid: u32, msg: &[u8]) -> i64 {
    // SAFETY: as `ipc_send`: one borrowed slice the kernel only reads.
    unsafe {
        call_raw(N_MK_IPC_SEND_TO_PID, [pid as u64, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0])
    }
}

/// Call `endpoint` with `req`, the answer into `resp`, waiting at most
/// `timeout_ms`, as `mk_ipc_call_timeout`; 0 does not mean without end,
/// it waits the kernel's default of five seconds.
pub fn ipc_call(endpoint: u64, req: &[u8], resp: &mut [u8], timeout_ms: u64) -> i64 {
    let (q, r) = (req.as_ptr() as u64, resp.as_mut_ptr() as u64);
    // SAFETY: `req` is borrowed and only read; `resp` is borrowed mutably,
    // so nothing else refers to it while the kernel writes at most its
    // length; each pointer goes with the length of its own slice.
    unsafe {
        call_raw(N_MK_IPC_CALL, [endpoint, q, req.len() as u64, r, resp.len() as u64, timeout_ms])
    }
}

/// Answer the caller `pid` with `msg`, as `mk_ipc_reply`.
pub fn ipc_reply(pid: u32, msg: &[u8]) -> i64 {
    // SAFETY: as `ipc_send`: one borrowed slice the kernel only reads.
    unsafe {
        call_raw(N_MK_IPC_REPLY, [pid as u64, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0])
    }
}

/// Answer the request `request` names with `msg`, as `mk_ipc_reply_to`.
pub fn ipc_reply_to(request: u64, msg: &[u8]) -> i64 {
    // SAFETY: as `ipc_send`: one borrowed slice the kernel only reads.
    unsafe {
        call_raw(N_MK_IPC_REPLY_TO, [request, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0])
    }
}
