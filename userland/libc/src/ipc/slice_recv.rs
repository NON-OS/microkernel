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

//! IPC receives into borrowed buffers: `mk_ipc_recv`, `mk_ipc_recv_from_at`
//! and `mk_ipc_recv_req` with every buffer a slice or a reference
//! (docs/security/holes.md, H-57).

use super::super::syscall::{call_raw, N_MK_IPC_RECV, N_MK_IPC_RECV_FROM, N_MK_IPC_RECV_REQ};
use super::recv_req::IpcReqMeta;

/// One message from `endpoint` into `buf`, waiting at most `timeout_ms`.
pub fn ipc_recv(endpoint: u64, buf: &mut [u8], timeout_ms: u64) -> i64 {
    // SAFETY: `buf` is borrowed mutably, so nothing else refers to it while
    // the kernel writes at most its length, passed with its pointer.
    unsafe {
        call_raw(
            N_MK_IPC_RECV,
            [endpoint, buf.as_mut_ptr() as u64, buf.len() as u64, timeout_ms, 0, 0],
        )
    }
}

/// As `ipc_recv`, with the pid of the sender into `sender` and, when `queued_ms`
/// is given, when the kernel queued the message, in `mk_uptime_ms` time.
pub fn ipc_recv_from(
    endpoint: u64,
    buf: &mut [u8],
    timeout_ms: u64,
    sender: &mut u32,
    queued_ms: Option<&mut u64>,
) -> i64 {
    let at = queued_ms.map_or(0, |q| q as *mut u64 as u64);
    let args = [
        endpoint,
        buf.as_mut_ptr() as u64,
        buf.len() as u64,
        timeout_ms,
        sender as *mut u32 as u64,
        at,
    ];
    // SAFETY: `buf`, `sender` and, when given, `queued_ms` are borrowed
    // mutably for the call, so the writes of the kernel (at most `buf` length,
    // one u32, one u64) land in memory nothing else refers to meanwhile.
    unsafe { call_raw(N_MK_IPC_RECV_FROM, args) }
}

/// One request from `endpoint` into `buf`, its meta into `meta`, as
/// `mk_ipc_recv_req`.
pub fn ipc_recv_req(endpoint: u64, buf: &mut [u8], timeout_ms: u64, meta: &mut IpcReqMeta) -> i64 {
    let meta_len = core::mem::size_of::<IpcReqMeta>() as u64;
    let args = [
        endpoint,
        buf.as_mut_ptr() as u64,
        buf.len() as u64,
        timeout_ms,
        meta as *mut IpcReqMeta as u64,
        meta_len,
    ];
    // SAFETY: `buf` and `meta` are borrowed mutably for the call; the kernel
    // writes at most `buf` length and `meta_len` bytes, `meta` size.
    unsafe { call_raw(N_MK_IPC_RECV_REQ, args) }
}
