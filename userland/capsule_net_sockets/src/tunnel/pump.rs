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
//! One turn of the work of the serve loop on its tunnels: each opening stepped
//! once, the outbound bytes of each open tunnel offered and its proxy asked for
//! inbound ones when due, every proxy call bounded by SLICE_MS. A blocking
//! connect is answered when its opening settles, and a watcher is told when
//! the readiness of a tunnel rises.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{mk_debug, mk_time_millis};
use nonos_route_link::{RouteStream, Slice};

use super::open::SLICE_MS;
use super::rules::IDLE_ASK_MS;
use super::rules::{level, send_fits, Phase, IN_MAX};
use super::table::{Entry, Link, TUNNELS};
use crate::protocol::{E_NO_TRANSPORT, E_OK};
use crate::server::respond::respond_to;

const FAILED: &[u8] = b"[SOCKETS] tunnel failed: the proxy refused or lost it\n";

/// One turn over every tunnel.
pub fn pump(tx: &mut [u8]) {
    let now = mk_time_millis();
    let mut buf = vec![0u8; nonos_route_link::CARRY_MAX];
    let mut list = TUNNELS.lock();
    let mut levels: Vec<(crate::sockets::SocketKey, u8, bool)> = Vec::new();
    for e in list.iter_mut() {
        match e.phase {
            Phase::Opening => step(e, tx),
            Phase::Open => carry(e, now, &mut buf),
            Phase::Ended | Phase::Broken => {}
        }
        admit(e, tx);
        let bits = level(e.phase, e.inbound.len(), e.outbound.len());
        levels.push((e.key, bits, bits & !e.told != 0));
        e.told = bits;
    }
    drop(list);
    for (key, bits, rose) in levels {
        super::io::mirror(key, bits);
        if rose {
            crate::watch::tell(key, bits);
        }
    }
}

/// Step an opening once; answer the connect waiting on it once it settles.
fn step(e: &mut Entry, tx: &mut [u8]) {
    let Link::Opening(opening) = &mut e.link else { return };
    let errno = match opening.step(SLICE_MS) {
        Slice::Waiting => return,
        Slice::Done => E_OK,
        Slice::Failed(_) => E_NO_TRANSPORT,
    };
    let link = core::mem::replace(&mut e.link, Link::Done);
    if let (E_OK, Link::Opening(opening)) = (errno, link) {
        e.link = Link::Open(opening.into_stream());
        e.phase = Phase::Open;
    } else {
        mk_debug(FAILED.as_ptr(), FAILED.len());
        e.phase = Phase::Broken;
    }
    // A caller that stopped waiting before the answer came believes the
    // connect failed, so a tunnel it never heard open is ended, not kept.
    if let Some(owed) = e.owed.take() {
        let heard = respond_to(owed.ipc, owed.op, errno, owed.request_id, tx) >= 0;
        if errno == E_OK && !heard {
            e.phase = Phase::Broken;
            e.link = Link::Done;
        }
    }
}

/// Offer what is still to go, then ask for what has come when it is due.
fn carry(e: &mut Entry, now: i64, buf: &mut [u8]) {
    let Link::Open(stream) = &mut e.link else { return };
    if !e.outbound.is_empty() {
        match stream.write_slice(&e.outbound, SLICE_MS) {
            Ok(n) => drop(e.outbound.drain(..n.min(e.outbound.len()))),
            Err(_) => return broken(e),
        }
    }
    if now < e.next_ask_ms || e.inbound.len() >= IN_MAX {
        return;
    }
    let room = (IN_MAX - e.inbound.len()).min(buf.len());
    match stream.read_slice(&mut buf[..room], SLICE_MS) {
        Ok(0) => {
            if ended(stream) {
                e.phase = Phase::Ended;
                e.link = Link::Done;
            } else {
                e.next_ask_ms = now.saturating_add(IDLE_ASK_MS);
            }
        }
        Ok(n) => e.inbound.extend_from_slice(&buf[..n]),
        Err(_) => broken(e),
    }
}

/// Take held sends, in the order they came, while each fits, answering each;
/// once the tunnel has ended or broken, answer every one as having no
/// transport.
fn admit(e: &mut Entry, tx: &mut [u8]) {
    while let Some((owed, bytes)) = e.held.first() {
        let errno = if matches!(e.phase, Phase::Ended | Phase::Broken) {
            E_NO_TRANSPORT
        } else if send_fits(e.phase, e.outbound.len(), bytes.len()) {
            e.outbound.extend_from_slice(bytes);
            E_OK
        } else {
            return;
        };
        let owed = *owed;
        e.held.remove(0);
        let _ = respond_to(owed.ipc, owed.op, errno, owed.request_id, tx);
    }
}

fn ended(stream: &RouteStream) -> bool {
    match stream {
        RouteStream::Proxied(t) => t.ended(),
        // Never built here: a tunnel is always a proxied stream (open.rs).
        RouteStream::Direct(_) => true,
    }
}

fn broken(e: &mut Entry) {
    mk_debug(FAILED.as_ptr(), FAILED.len());
    e.phase = Phase::Broken;
    e.link = Link::Done;
}
