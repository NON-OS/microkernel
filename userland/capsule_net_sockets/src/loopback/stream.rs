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

//! Loopback streams: two sockets of this service paired, each end bytes
//! queued at the other. A send that does not fit is held and answered once
//! a read makes room, as a full TCP send buffer makes a send wait. Closing
//! an end, or shutting its write half, is the other end end of stream.

extern crate alloc;

use alloc::vec::Vec;

use spin::Mutex;

use super::rules::{level, stream_fits, STREAM_IN_MAX};
use crate::protocol::{E_NO_TRANSPORT, E_OK, E_RX_EMPTY};
use crate::sockets::{SocketKey, SOCKETS};

/// The call a held send answers once its bytes fit.
#[derive(Clone, Copy)]
pub struct Owed {
    pub ipc: u64,
    pub op: u16,
    pub request_id: u32,
}

struct End {
    key: SocketKey,
    peer: SocketKey,
    inbound: Vec<u8>,
    /// The peer sends no more: what is held is the last of it.
    fin: bool,
    /// The peer is gone: a send has nowhere to go.
    gone: bool,
    held: Vec<(Owed, Vec<u8>)>,
}

static ENDS: Mutex<Vec<End>> = Mutex::new(Vec::new());

fn new(key: SocketKey, peer: SocketKey) -> End {
    End { key, peer, inbound: Vec::new(), fin: false, gone: false, held: Vec::new() }
}

/// Pair `a` and `b`, the peer of each the other.
pub fn pair(a: SocketKey, b: SocketKey) {
    let mut ends = ENDS.lock();
    ends.push(new(a, b));
    ends.push(new(b, a));
    drop(ends);
    settle(&[a, b], &[]);
}

/// Loopback stream ends `pid` holds.
pub fn held_by(pid: u32) -> usize {
    ENDS.lock().iter().filter(|e| e.key.pid == pid).count()
}

/// Queue `payload` at `key` peer: Some(E_OK) when it fits, Some of no
/// transport once the peer is gone, None while it waits for room.
pub fn send(key: SocketKey, payload: &[u8], owed: Owed) -> Option<u16> {
    let mut ends = ENDS.lock();
    let i = ends.iter().position(|e| e.key == key)?;
    let peer = ends[i].peer;
    let Some(p) = ends.iter().position(|e| e.key == peer).filter(|_| !ends[i].gone) else {
        return Some(E_NO_TRANSPORT);
    };
    let answer = if ends[i].held.is_empty() && stream_fits(ends[p].inbound.len(), payload.len()) {
        ends[p].inbound.extend_from_slice(payload);
        Some(E_OK)
    } else {
        ends[i].held.push((owed, payload.to_vec()));
        None
    };
    drop(ends);
    settle(&[key, peer], &[]);
    answer
}

/// Up to `out.len()` bytes for `key`: Ok(0) is the end of the stream and
/// E_RX_EMPTY nothing yet. A read admits the peer held sends it made room for.
pub fn recv(key: SocketKey, out: &mut [u8]) -> Result<usize, u16> {
    let mut ends = ENDS.lock();
    let i = ends.iter().position(|e| e.key == key).ok_or(E_NO_TRANSPORT)?;
    if ends[i].inbound.is_empty() {
        return if ends[i].fin { Ok(0) } else { Err(E_RX_EMPTY) };
    }
    let n = out.len().min(ends[i].inbound.len());
    out[..n].copy_from_slice(&ends[i].inbound[..n]);
    ends[i].inbound.drain(..n);
    let peer = ends[i].peer;
    let mut answered = Vec::new();
    if let Some(p) = ends.iter().position(|e| e.key == peer) {
        while let Some((owed, bytes)) = ends[p].held.first() {
            if !stream_fits(ends[i].inbound.len(), bytes.len()) {
                break;
            }
            let (owed, bytes) = (*owed, bytes.clone());
            ends[i].inbound.extend_from_slice(&bytes);
            ends[p].held.remove(0);
            answered.push((owed, E_OK));
        }
    }
    drop(ends);
    settle(&[key, peer], &answered);
    Ok(n)
}

#[path = "stream_end.rs"]
mod end;
use end::settle;
pub use end::{close, finish};
