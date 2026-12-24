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

//! RESOLVE_A: a .onion or .local name is answered at once, with one line
//! that says so and does not name it, and never asked for (`never_asked`). Any other is asked of every DNS server the lease named
//! at once, and again while it has not answered (`asks`), and the caller
//! waits in `pending`; the serve loop answers it after a poll (`settle`)
//! with the first address any server gives, so a lookup never holds the
//! loop that serves everyone else, and one server down does not fail it. smoltcp moves to a second server only after ten seconds, well
//! past TIMEOUT_MS and the two seconds the browser waits.

use super::answer::{ask, cancel, err};
use super::asks::Asks;
use super::lookups::{Lookup, NAME_MAX, PENDING, TIMEOUT_MS};
use super::pending::Waiting;
use crate::protocol::dns::{E_NAME_INVALID, E_NOT_DIRECT, E_NO_LEASE, E_SERVFAIL};
use crate::server::parse_req::Request;
use crate::state::{self, DNS_SERVERS};
use nonos_libc::mk_uptime_ms;
use nonos_libc::slice::bytes::debug_line;

pub use super::lookups::waiting;
pub use super::settle::{settle, settle_for};

pub fn handle(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let chosen = nonos_route_choice::read().choice;
    if !super::route_gate::clear_lookup_allowed(chosen) {
        return err(sender_pid, req.request_id, E_NOT_DIRECT, tx);
    }
    let name = match core::str::from_utf8(body) {
        Ok(s) if !s.is_empty() && s.len() <= NAME_MAX => s,
        _ => return err(sender_pid, req.request_id, E_NAME_INVALID, tx),
    };
    if super::never_asked::never_asked(name) {
        let line = b"[NET-CORE] dns: a .onion or .local name is asked of no server\n";
        let _ = debug_line(line.as_ref());
        return err(sender_pid, req.request_id, E_NAME_INVALID, tx);
    }
    let now = mk_uptime_ms();
    let mut kept = [0u8; NAME_MAX];
    kept[..name.len()].copy_from_slice(name.as_bytes());
    let started = state::with_dns(|iface, sockets, dns| {
        let mut lookup = Lookup {
            generation: state::generation(),
            dns,
            asks: [Asks::new(); DNS_SERVERS],
            name: kept,
            name_len: name.len(),
            started_ms: now,
        };
        ask(iface, sockets, &mut lookup, now);
        lookup
    });
    let lookup = match started {
        Some(l) if l.asks.iter().any(Asks::started) => l,
        Some(_) => return err(sender_pid, req.request_id, E_NAME_INVALID, tx),
        None => return err(sender_pid, req.request_id, E_NO_LEASE, tx),
    };
    let w = Waiting {
        pid: sender_pid,
        ipc: crate::server::runner::received_request(),
        request_id: req.request_id,
        query: lookup,
        deadline_ms: now + TIMEOUT_MS,
    };
    if let Err(mut w) = PENDING.lock().add(w) {
        cancel(&mut w.query);
        err(sender_pid, req.request_id, E_SERVFAIL, tx);
    }
}
