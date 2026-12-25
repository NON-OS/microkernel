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

//! The upstream exchange: resends the query every 400 ms for up to 3 s and takes
//! only replies from the upstream address and port 53. A .onion name is
//! answered NXDOMAIN before any query (RFC 7686): it lives inside Tor alone,
//! and asking a resolver for it would say it over the wire.

use core::str;

use nonos_libc::{mk_time_millis, mk_yield};

use crate::dns::Answer;
use crate::protocol::{E_NAME_INVALID, E_NO_RESOLVER, E_NXDOMAIN, E_TIMEOUT};
use crate::server::handlers::resolve_reply::parse_response;
use crate::state::{local_port, next_xid, udp_port, upstream, DNS_PORT, NO_UPSTREAM};
use crate::udp_client::{recv_from, send_to};

const DEADLINE_MS: i64 = 3000;
const RESEND_MS: i64 = 400;

pub fn name(body: &[u8]) -> Result<&str, u16> {
    if body.is_empty() || body.len() > 255 {
        return Err(E_NAME_INVALID);
    }
    let name = str::from_utf8(body).map_err(|_| E_NAME_INVALID)?;
    if onion(name) {
        return Err(E_NXDOMAIN);
    }
    Ok(name)
}

/// Whether `name` is in the .onion domain, in any case, with or without
/// the root's trailing dot.
fn onion(name: &str) -> bool {
    let name = name.strip_suffix('.').unwrap_or(name).as_bytes();
    let suffix = b".onion";
    name.eq_ignore_ascii_case(&suffix[1..])
        || (name.len() > suffix.len()
            && name[name.len() - suffix.len()..].eq_ignore_ascii_case(suffix))
}

pub fn exchange(query: &[u8], xid: u16) -> Result<Answer, u16> {
    let upstream = upstream();
    /* No resolver the network named or an admin set: the name goes nowhere. */
    if upstream == NO_UPSTREAM {
        return Err(E_NO_RESOLVER);
    }
    let lport = local_port().ok_or(E_TIMEOUT)?;
    let t0 = mk_time_millis();
    let mut last_send = t0 - RESEND_MS;
    while mk_time_millis().wrapping_sub(t0) <= DEADLINE_MS {
        if mk_time_millis().wrapping_sub(last_send) >= RESEND_MS
            && send_to(udp_port(), lport, upstream, DNS_PORT, query).is_ok()
        {
            last_send = mk_time_millis();
        }
        match recv_from(udp_port(), lport) {
            Ok(d) if d.src == upstream && d.src_port == DNS_PORT => {
                match parse_response(query, &d.payload, xid) {
                    Err(E_TIMEOUT) => mk_yield(),
                    other => return other,
                };
            }
            _ => {
                mk_yield();
            }
        }
    }
    Err(E_TIMEOUT)
}

/*
 * The address of the type that was asked for. A NOERROR reply that carries
 * only another type has no answer to give, and says so the way NXDOMAIN
 * does: the name has nothing of that type, which retrying will not change.
 */
pub fn address<T>(ip: Option<T>) -> Result<T, u16> {
    ip.ok_or(E_NXDOMAIN)
}

pub fn xid() -> Option<u16> {
    next_xid()
}
