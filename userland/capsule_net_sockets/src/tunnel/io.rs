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
//! What a tunnelled stream shows its caller, from what it holds: the rules
//! The requests of What a caller do to a tunnelled stream: a send queues bytes
//! for the pump to carry, a read takes what the pump brought, and the
//! readiness is read off what is held. Closing drops the tunnel, which
//! resets its stream at the proxy and ends it there.

extern crate alloc;

use super::rules::{empty_read, level, send_fits, EmptyRead, Phase};
use super::table::{with, Entry, TUNNELS};
use crate::protocol::{E_NO_TRANSPORT, E_OK, E_RX_EMPTY, E_TABLE_FULL};
use crate::server::parse_req::HDR_LEN;
use crate::server::respond::respond_to;
use crate::sockets::{SocketKey, SOCKETS};

/// Queue `payload` whole, or refuse it: E_TABLE_FULL while the tunnel is
/// still opening or has no room yet (try again), E_NO_TRANSPORT once it has
/// ended or broken.
pub fn send(key: SocketKey, payload: &[u8]) -> u16 {
    let (errno, bits) = with(key, |e| {
        let errno = take(e, payload);
        (errno, level(e.phase, e.inbound.len(), e.outbound.len()))
    })
    .unwrap_or((E_NO_TRANSPORT, 0));
    mirror(key, bits);
    errno
}

fn take(e: &mut Entry, payload: &[u8]) -> u16 {
    if send_fits(e.phase, e.outbound.len(), payload.len()) {
        e.outbound.extend_from_slice(payload);
        E_OK
    } else if matches!(e.phase, Phase::Ended | Phase::Broken) {
        E_NO_TRANSPORT
    } else {
        E_TABLE_FULL
    }
}

/// Take up to `out.len()` bytes: Ok(0) is the end of the stream, and
/// E_RX_EMPTY says nothing has come yet, as the read of a TCP stream says it.
pub fn recv(key: SocketKey, out: &mut [u8]) -> Result<usize, u16> {
    let (got, bits) = with(key, |e| {
        let got = give(e, out);
        (got, level(e.phase, e.inbound.len(), e.outbound.len()))
    })
    .unwrap_or((Err(E_NO_TRANSPORT), 0));
    mirror(key, bits);
    got
}

fn give(e: &mut Entry, out: &mut [u8]) -> Result<usize, u16> {
    if e.inbound.is_empty() {
        return match empty_read(e.phase) {
            EmptyRead::Nothing => Err(E_RX_EMPTY),
            EmptyRead::End => Ok(0),
            EmptyRead::Gone => Err(E_NO_TRANSPORT),
        };
    }
    let n = out.len().min(e.inbound.len());
    out[..n].copy_from_slice(&e.inbound[..n]);
    e.inbound.drain(..n);
    Ok(n)
}

/// Keep `key` readiness on its socket record, where a poll and a watch
/// read it.
pub fn mirror(key: SocketKey, bits: u8) {
    let _ = SOCKETS.with(key, |s| s.tunnel_level = bits);
}

/// Drop `key` tunnel, ending its stream at the proxy. A blocking connect
/// still waiting on its opening is answered now, as having no transport.
pub fn close(key: SocketKey) {
    let mut list = TUNNELS.lock();
    let owed = list.iter_mut().find(|e| e.key == key).and_then(|e| e.owed.take());
    list.retain(|e| e.key != key);
    drop(list);
    if let Some(o) = owed {
        let mut tx = alloc::vec![0u8; HDR_LEN];
        let _ = respond_to(o.ipc, o.op, E_NO_TRANSPORT, o.request_id, &mut tx);
    }
}
