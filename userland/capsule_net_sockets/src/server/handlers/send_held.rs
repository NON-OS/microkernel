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

//! A stream send net.tcp has no room for yet is held here and answered
//! later, so one peer that stops reading never stops the serve loop that
//! every other app's calls go through. Each pass of the loop offers every
//! held send once (`pump`); a send not taken whole within SEND_DEADLINE_MS
//! is answered E_SHORT_WRITE, as before. Sends of one socket keep their
//! order: a later one waits behind the one held.

extern crate alloc;

use alloc::vec::Vec;

use nonos_libc::mk_uptime_ms;
use spin::Mutex;

use crate::clients::tcp;
use crate::protocol::{E_NO_TRANSPORT, E_OK, OP_SEND};
use crate::server::respond::respond_to;
use crate::sockets::{SocketKey, SOCKETS};

/// How long a send may wait for room before it is answered E_SHORT_WRITE.
pub const SEND_DEADLINE_MS: i64 = 10_000;
pub const E_SHORT_WRITE: u16 = 24;

/// The call a held send still owes its answer to: the kernel id of that
/// call, so the answer reaches it and never a later one.
#[derive(Clone, Copy)]
pub struct Owed {
    pub ipc: u64,
    pub request_id: u32,
}

struct Held {
    key: SocketKey,
    transport: u32,
    payload: Vec<u8>,
    sent: usize,
    until: i64,
    owed: Owed,
}

static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());

/// Whether a send is held, so the loop comes back to offer it again.
pub fn waiting() -> bool {
    !HELD.lock().is_empty()
}

/// Send `payload` on `transport`, the connection of `key`: the errno to
/// answer now, or None when the rest is held and answered by `pump`.
pub fn send(key: SocketKey, transport: u32, payload: &[u8], owed: Owed) -> Option<u16> {
    let until = mk_uptime_ms().saturating_add(SEND_DEADLINE_MS);
    let mut held = HELD.lock();
    let sent = match held.iter().any(|h| h.key == key) {
        // Behind a send of the same socket: offered once that one is out.
        true => 0,
        false => match tcp::offer(crate::state::tcp(), transport, payload, 0) {
            Ok(sent) if sent == payload.len() => return Some(E_OK),
            Ok(sent) => sent,
            Err(errno) => return Some(errno),
        },
    };
    held.push(Held { key, transport, payload: payload.to_vec(), sent, until, owed });
    None
}

/// Offer each held send once and answer every one that is out, failed, gone
/// or past its deadline.
pub fn pump(tx: &mut [u8]) {
    let now = mk_uptime_ms();
    let mut held = HELD.lock();
    let mut i = 0;
    while i < held.len() {
        let first = held[..i].iter().all(|h| h.key != held[i].key);
        let errno = match first {
            false => None,
            true => step(&mut held[i], now),
        };
        match errno {
            Some(errno) => {
                let h = held.remove(i);
                let _ = respond_to(h.owed.ipc, OP_SEND, errno, h.owed.request_id, tx);
            }
            None => i += 1,
        }
    }
}

/// One offer of `h`: the answer it is owed now, or None to keep holding it.
fn step(h: &mut Held, now: i64) -> Option<u16> {
    let same = SOCKETS.with(h.key, |s| s.transport_handle) == Some(h.transport);
    if !same {
        return Some(E_NO_TRANSPORT);
    }
    match tcp::offer(crate::state::tcp(), h.transport, &h.payload, h.sent) {
        Ok(sent) if sent == h.payload.len() => Some(E_OK),
        Ok(sent) => {
            h.sent = sent;
            (now >= h.until).then_some(E_SHORT_WRITE)
        }
        Err(errno) => Some(errno),
    }
}
