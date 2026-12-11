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

//! The slice-taking calls nonos_userland_libc wraps its raw ones in
//! (libc/src/ipc/slice.rs, slice_recv.rs, slice/bytes.rs, slice/service.rs),
//! answered by the raw ones of this shim, so a capsule that moved to them runs
//! here unchanged.

use crate::ipc::{mk_ipc_recv_req, mk_ipc_reply_to, IpcReqMeta};
use crate::{mk_ipc_call_timeout, mk_ipc_recv_from, mk_ipc_reply, mk_ipc_send_to_pid};
use crate::{mk_service_lookup, mk_syscall_raw};

/// Send `msg` to process `pid`, as `mk_ipc_send_to_pid`.
pub fn ipc_send_to_pid(pid: u32, msg: &[u8]) -> i64 {
    mk_ipc_send_to_pid(pid, msg.as_ptr(), msg.len())
}

/// Call `endpoint` with `req`, the answer into `resp`; the timeout is kept
/// as `mk_ipc_call_timeout` keeps it.
pub fn ipc_call(endpoint: u64, req: &[u8], resp: &mut [u8], timeout_ms: u64) -> i64 {
    mk_ipc_call_timeout(
        endpoint,
        req.as_ptr(),
        req.len(),
        resp.as_mut_ptr(),
        resp.len(),
        timeout_ms,
    )
}

/// Answer the caller `pid` with `msg`, as `mk_ipc_reply`.
pub fn ipc_reply(pid: u32, msg: &[u8]) -> i64 {
    mk_ipc_reply(pid, msg.as_ptr(), msg.len())
}

/// One message from `endpoint`: nothing arrives on the host (ipc/req.rs).
pub fn ipc_recv(endpoint: u64, buf: &mut [u8], timeout_ms: u64) -> i64 {
    let mut sender = 0u32;
    mk_ipc_recv_from(endpoint, buf.as_mut_ptr(), buf.len(), timeout_ms, &mut sender)
}

/// The thread group `pid` belongs to, as the shim MkThreadGroup answers.
pub fn mk_thread_group(pid: u32) -> i64 {
    mk_syscall_raw(i64::from(u32::from_le_bytes(*b"MTGR")), [u64::from(pid), 0, 0, 0, 0, 0])
}

/// One request into `buf`, its meta into `meta`, as `mk_ipc_recv_req`.
pub fn ipc_recv_req(endpoint: u64, buf: &mut [u8], timeout_ms: u64, meta: &mut IpcReqMeta) -> i64 {
    mk_ipc_recv_req(endpoint, buf.as_mut_ptr(), buf.len(), timeout_ms, meta)
}

/// Answer request `request` with `msg`, as `mk_ipc_reply_to`.
pub fn ipc_reply_to(request: u64, msg: &[u8]) -> i64 {
    mk_ipc_reply_to(request, msg.as_ptr(), msg.len())
}

/// `service_lookup` into the outputs of the caller, each optional.
pub fn service_lookup_into(name: &[u8], port: Option<&mut u32>, pid: Option<&mut u32>) -> i64 {
    let (mut p, mut d) = (0u32, 0u32);
    let rc = mk_service_lookup(name.as_ptr(), name.len(), &mut p, &mut d);
    if let Some(out) = port {
        *out = p;
    }
    if let Some(out) = pid {
        *out = d;
    }
    rc
}

/// One diagnostic line; empty is refused, as the library refuses it.
pub fn debug_line(line: &[u8]) -> i64 {
    if line.is_empty() {
        return -22;
    }
    crate::mk_debug(line.as_ptr(), line.len())
}

/// Fill `buf` from the fixed stream of the shim, as `crypto_random`.
pub fn random_fill(buf: &mut [u8]) -> i64 {
    crate::crypto_random(buf.as_mut_ptr(), buf.len())
}
