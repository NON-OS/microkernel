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

//! A name's address, asked of net.dns once and remembered.
//!
//! net.sockets can resolve and connect in one call, but that call blocks the
//! window for as long as the handshake takes. Knowing the address first lets
//! the connect be started and polled instead.

use super::ask::{ask, Fault};
use super::constants::{DNS_MAGIC, DNS_SERVICE, OP_RESOLVE_A};
use super::resolve_cache::{cached, remember};
use crate::browser::fetch::Resolved;

/* net.dns's E_TIMEOUT: no upstream server answered it within its deadline. */
const NO_UPSTREAM: u16 = 6;
/* net.dns's E_SERVFAIL: the server answered with a refusal or a failure
 * (any code but NXDOMAIN), or with nothing it could read. */
const SERVER_FAILED: u16 = 8;

/* net.dns's E_BAD_ANSWER: the server's reply to this query could not be
 * read. */
const BAD_ANSWER: u16 = 13;

/* net.dns's E_NO_RESOLVER: the network named no DNS server, so it sent
 * nothing. */
const NO_RESOLVER: u16 = 14;

/* Longer than net.dns gives the server (its DEADLINE_MS, 3 s), so its own
 * word on a server that never answered arrives rather than this wait's. */
const RESOLVE_MS: u64 = 4000;

/// Ask net.dns for `host`, once. `Unavailable` when it cannot be asked;
/// every other way it fails is said as itself, and nothing else is asked.
pub fn resolve(host: &str) -> Resolved {
    // net.dns asks in the clear; only a page whose network is Direct is
    // resolved that way.
    if !super::mixnet::direct_allowed() {
        return Resolved::Unavailable;
    }
    if let Some(ip) = cached(host) {
        return Resolved::Ip(ip);
    }
    let port = super::lookup(DNS_SERVICE);
    if port == 0 || host.is_empty() || host.len() > 253 {
        return Resolved::Unavailable;
    }
    let mut rx = [0u8; 24];
    match ask(port, DNS_MAGIC, OP_RESOLVE_A, host.as_bytes(), &mut rx, RESOLVE_MS) {
        Ok(n) if n >= 24 => {
            let ip = [rx[20], rx[21], rx[22], rx[23]];
            remember(host, ip);
            Resolved::Ip(ip)
        }
        /* No upstream server answered net.dns (its E_TIMEOUT): no name will
         * resolve, so it is said as the network, not the spelling. */
        Err(Fault::Status(NO_UPSTREAM)) => Resolved::NoDns,
        /* The server would not answer for the name: said as the server's,
         * not as the spelling. */
        Err(Fault::Status(SERVER_FAILED)) => Resolved::Refused,
        /* An answer that failed its check: the server's, as net.dns read
         * it, or net.dns's own reply, too short or not its frame. */
        Err(Fault::Status(BAD_ANSWER) | Fault::Garbled) | Ok(_) => Resolved::BadAnswer,
        /* The network named no DNS server: nothing was asked of anyone. */
        Err(Fault::Status(NO_RESOLVER)) => Resolved::NoResolver,
        /* A name that does not exist. */
        Err(Fault::Status(_)) => Resolved::Unknown,
        /* net.dns gave no word at all in its own deadline and more. */
        Err(Fault::Lost) => Resolved::NoDns,
    }
}
