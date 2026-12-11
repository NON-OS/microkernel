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

//! What a PEEK took off the transport of a socket and has not yet been read.
//!
//! A transport hands its bytes out once, so a peek takes them and holds them
//! here, and the next RECV on that socket is served from them first. A
//! the held bytes of stream are a front of its stream, topped up by a later peek;
//! a datagram are one whole datagram, sender first, as RECV hands it. At
//! most RECV_MAX bytes are held for a socket, and they go when it closes.

use alloc::vec::Vec;

use spin::Mutex;

use crate::sockets::SocketKey;

struct Held {
    key: SocketKey,
    data: Vec<u8>,
}

static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());

fn same(a: SocketKey, b: SocketKey) -> bool {
    a.pid == b.pid && a.handle == b.handle
}

/// How many bytes are held for `key`.
pub fn len(key: SocketKey) -> usize {
    HELD.lock().iter().find(|h| same(h.key, key)).map_or(0, |h| h.data.len())
}

/// Add `bytes` behind what is held for `key`.
pub fn add(key: SocketKey, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    let mut held = HELD.lock();
    match held.iter_mut().find(|h| same(h.key, key)) {
        Some(h) => h.data.extend_from_slice(bytes),
        None => held.push(Held { key, data: bytes.to_vec() }),
    }
}

/// Copy the front of what is held for `key` into `out`, leaving it held.
pub fn look(key: SocketKey, out: &mut [u8]) -> usize {
    let held = HELD.lock();
    let Some(h) = held.iter().find(|h| same(h.key, key)) else { return 0 };
    let n = h.data.len().min(out.len());
    out[..n].copy_from_slice(&h.data[..n]);
    n
}

/// Move the front of what is held for `key` into `out`. A stream keeps the
/// rest for the next read; a datagram is read whole or cut, as UDP cuts it,
/// and what did not fit is gone.
pub fn take(key: SocketKey, out: &mut [u8], datagram: bool) -> Option<usize> {
    let mut held = HELD.lock();
    let at = held.iter().position(|h| same(h.key, key))?;
    let n = held[at].data.len().min(out.len());
    out[..n].copy_from_slice(&held[at].data[..n]);
    if datagram || n == held[at].data.len() {
        held.swap_remove(at);
    } else {
        held[at].data.drain(..n);
    }
    Some(n)
}

/// Forget what is held for a socket; it is closing, and its handle may be
/// handed to another socket.
pub fn release(key: SocketKey) {
    HELD.lock().retain(|h| !same(h.key, key));
}
