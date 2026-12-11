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

//! The ends of a loopback stream: shutting a write half or closing an end is the
//! peer end of stream, and each change of what is held is mirrored onto
//! the sockets' records and told to their watchers.

extern crate alloc;

use alloc::vec::Vec;

use super::{level, Owed, SocketKey, ENDS, E_NO_TRANSPORT, SOCKETS};
use crate::server::parse_req::HDR_LEN;
use crate::server::respond::respond_to;

/// `key` sends no more: its peer reads to the end of what is held.
pub fn finish(key: SocketKey) {
    let peer = {
        let mut ends = ENDS.lock();
        let Some(peer) = ends.iter().find(|e| e.key == key).map(|e| e.peer) else { return };
        ends.iter_mut().filter(|e| e.key == peer).for_each(|e| e.fin = true);
        peer
    };
    settle(&[key, peer], &[]);
}

/// Drop `key` end. Its peer reads to the end of what is held, and every
/// send held either way is answered as having no transport.
pub fn close(key: SocketKey) {
    let mut answered = Vec::new();
    let peer = {
        let mut ends = ENDS.lock();
        let Some(i) = ends.iter().position(|e| e.key == key) else { return };
        let gone = ends.remove(i);
        answered.extend(gone.held.iter().map(|(o, _)| (*o, E_NO_TRANSPORT)));
        for e in ends.iter_mut().filter(|e| e.key == gone.peer) {
            e.fin = true;
            e.gone = true;
            answered.extend(e.held.drain(..).map(|(o, _)| (o, E_NO_TRANSPORT)));
        }
        gone.peer
    };
    settle(&[peer], &answered);
}

/// Mirror `keys`' readiness onto their sockets and tell their watchers,
/// then answer the held sends `answered` settles.
pub(super) fn settle(keys: &[SocketKey], answered: &[(Owed, u16)]) {
    let mut bits = Vec::new();
    {
        let ends = ENDS.lock();
        for &k in keys {
            let Some(e) = ends.iter().find(|e| e.key == k) else { continue };
            let room = !e.gone
                && e.held.is_empty()
                && ends.iter().any(|p| p.key == e.peer && p.inbound.len() < super::STREAM_IN_MAX);
            bits.push((k, level(e.inbound.len(), e.fin, room)));
        }
    }
    for (k, b) in bits {
        let _ = SOCKETS.with(k, |s| s.tunnel_level = b);
        crate::watch::tell(k, b);
    }
    let mut tx = alloc::vec![0u8; HDR_LEN];
    for (o, errno) in answered {
        let _ = respond_to(o.ipc, o.op, *errno, o.request_id, &mut tx);
    }
}
