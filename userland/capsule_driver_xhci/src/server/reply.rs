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

//! Reply routing for the request currently being served. The server
//! loop is strictly sequential: one `recv_from`, one dispatch, one
//! reply. So the sender pid captured before dispatch is the correct
//! destination for every send the handlers emit. A capsule caller
//! (pid != 0) gets a correlation-matched `mk_ipc_reply` delivered to
//! its own reply inbox; a kernel-internal caller (pid 0) keeps the
//! legacy fixed reply endpoint it drains by request id.

use core::sync::atomic::Ordering;

use nonos_libc::{ipc_reply, ipc_send};

use super::served::served;
use crate::protocol::KERNEL_REPLY_ENDPOINT;

pub use super::vouch::{vouch, vouched};

pub fn set_sender(pid: u32) {
    served(|s| s.sender.store(pid, Ordering::Relaxed));
    super::vouch::unvouch();
    begin_request();
}

/// The pid of the client whose request is being served, 0 for the kernel.
pub fn sender() -> u32 {
    served(|s| s.sender.load(Ordering::Relaxed))
}

/// While set, the reply of a handler is held in its buffer rather than sent, so
/// the controller multiplexer can read it, rewrite the ids in it, and send
/// it itself (`mux`). Run `f` so; returns the length of the reply it built,
/// 0 if it sent none.
pub fn captured(f: impl FnOnce()) -> usize {
    served(|s| {
        s.captured_len.store(0, Ordering::Relaxed);
        s.capture.store(true, Ordering::Relaxed);
    });
    f();
    served(|s| {
        s.capture.store(false, Ordering::Relaxed);
        s.captured_len.load(Ordering::Relaxed)
    })
}

pub fn send(msg: &[u8]) {
    if served(|s| s.capture.load(Ordering::Relaxed)) {
        served(|s| s.captured_len.store(msg.len(), Ordering::Relaxed));
        return;
    }
    let pid = sender();
    let rc = if pid != 0 { ipc_reply(pid, msg) } else { ipc_send(KERNEL_REPLY_ENDPOINT, msg) };
    served(|s| {
        s.sent.fetch_add(1, Ordering::Relaxed);
        if rc < 0 {
            s.refused.store(rc, Ordering::Relaxed);
        }
    });
}

/// A request is taken: no reply sent for it yet, none refused.
pub fn begin_request() {
    served(|s| {
        s.sent.store(0, Ordering::Relaxed);
        s.refused.store(0, Ordering::Relaxed);
    });
}

/// The replies sent for the request since `begin_request`; the loop
/// answers one that got none (runner.rs).
pub fn replies() -> u32 {
    served(|s| s.sent.load(Ordering::Relaxed))
}

/// The errno of a reply the kernel refused since `begin_request`, if any.
pub fn refused() -> Option<i64> {
    let rc = served(|s| s.refused.load(Ordering::Relaxed));
    (rc < 0).then_some(rc)
}
