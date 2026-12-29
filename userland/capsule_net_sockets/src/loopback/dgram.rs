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

//! Loopback datagrams: one sent to 127.0.0.0/8 and a port goes into the
//! queue of the datagram socket of the same run bound to that port, if any,
//! as the RECV answer it will be: the address of the sender (127.0.0.1 and
//! its bound port), then the payload. None bound, a socket of another run
//! only (dgram_rule.rs), or a full queue, drops it, as UDP does: a sender
//! learns nothing of the ports of other runs.

extern crate alloc;

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use spin::Mutex;

use super::dgram_rule::takes;
use super::rules::dgram_fits;
use crate::sockets::{Kind, SocketKey, SOCKETS};

struct Queue {
    key: SocketKey,
    held: VecDeque<Vec<u8>>,
    bytes: usize,
}

static QUEUES: Mutex<Vec<Queue>> = Mutex::new(Vec::new());

/// The datagram socket of the run `owner` bound to `port`.
pub fn bound_to(owner: u32, port: u16) -> Option<SocketKey> {
    SOCKETS
        .first(|s| {
            takes(owner, s.key.pid)
                && s.kind == Kind::Datagram
                && s.bound
                && s.local.is_some_and(|l| l.port == port)
        })
        .map(|s| s.key)
}

/// Deliver `payload` the run `sender` sends from its local port `from` to
/// its socket bound to port `to`: true when it was queued, false when it was
/// dropped.
pub fn deliver(sender: u32, from: u16, to: u16, payload: &[u8]) -> bool {
    let Some(key) = bound_to(sender, to) else { return false };
    let mut qs = QUEUES.lock();
    if !qs.iter().any(|q| q.key == key) {
        qs.push(Queue { key, held: VecDeque::new(), bytes: 0 });
    }
    let Some(q) = qs.iter_mut().find(|q| q.key == key) else { return false };
    if !dgram_fits(q.held.len(), q.bytes, payload.len()) {
        return false;
    }
    let mut d = Vec::with_capacity(6 + payload.len());
    d.extend_from_slice(&[127, 0, 0, 1]);
    d.extend_from_slice(&from.to_le_bytes());
    d.extend_from_slice(payload);
    q.bytes += payload.len();
    q.held.push_back(d);
    drop(qs);
    crate::watch::tell(key, crate::watch::table::READ);
    true
}

/// The next datagram for `key` into `out`, cut to its length, as RECV
/// answers one; None when none is held.
pub fn take(key: SocketKey, out: &mut [u8]) -> Option<usize> {
    let mut qs = QUEUES.lock();
    let q = qs.iter_mut().find(|q| q.key == key)?;
    let d = q.held.pop_front()?;
    q.bytes -= d.len() - 6;
    let n = d.len().min(out.len());
    out[..n].copy_from_slice(&d[..n]);
    Some(n)
}

/// Whether a datagram is held for `key`.
pub fn waiting(key: SocketKey) -> bool {
    QUEUES.lock().iter().any(|q| q.key == key && !q.held.is_empty())
}

/// Drop what is held for `key`, as its socket closes.
pub fn forget(key: SocketKey) {
    QUEUES.lock().retain(|q| q.key != key);
}
