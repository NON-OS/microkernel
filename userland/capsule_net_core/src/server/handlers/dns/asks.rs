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
//! Asking one server again while its answer is not in. smoltcp resends a
//! query after one second and then two more, so on a link with a one-second
//! round trip only two of its sends can be answered inside a lookup's three
//! seconds. Each server is asked anew every `RESEND_MS`, up to `ASKS`
//! queries, and the first answer to any of them is the server's. A server
//! that fails one has said what it knows, and is not asked again. Kept free
//! of net.core's state so the host proofs drive it over smoltcp unchanged.

use smoltcp::iface::Interface;
use smoltcp::socket::dns::{GetQueryResultError, QueryHandle, Socket as DnsSocket};
use smoltcp::wire::{DnsQueryType, IpAddress};

use super::verdict::Found;

/// The most queries one lookup sends one server.
pub const ASKS: usize = 3;
/// How long a lookup waits on a server before asking it again.
pub const RESEND_MS: i64 = 700;

/// How many queries a lookup started at `started_ms` has sent each server
/// by `now_ms`.
pub fn due(started_ms: i64, now_ms: i64) -> usize {
    let waited = now_ms.saturating_sub(started_ms).max(0) / RESEND_MS;
    usize::try_from(waited).map_or(ASKS, |n| n.saturating_add(1).min(ASKS))
}

/// The queries one lookup has sent one server.
#[derive(Clone, Copy)]
pub struct Asks {
    queries: [Option<QueryHandle>; ASKS],
    asked: usize,
    failed: bool,
}

impl Default for Asks {
    fn default() -> Self {
        Self::new()
    }
}

impl Asks {
    pub const fn new() -> Self {
        Self { queries: [None; ASKS], asked: 0, failed: false }
    }

    /// Whether any query to this server is out.
    pub fn started(&self) -> bool {
        self.queries.iter().any(Option::is_some)
    }

    /// Send what is `due` and not yet sent, unless the server has failed one.
    pub fn ask(
        &mut self,
        iface: &mut Interface,
        socket: &mut DnsSocket<'_>,
        name: &str,
        due: usize,
    ) {
        while !self.failed && self.asked < due.min(ASKS) {
            let query = socket.start_query(iface.context(), name, DnsQueryType::A).ok();
            self.queries[self.asked] = query;
            self.asked += 1;
        }
    }

    /// The server's verdict: the first address any query got, failed once
    /// one has failed or none is out, pending otherwise. A query read is
    /// dropped, as smoltcp frees its slot then.
    pub fn read(&mut self, socket: &mut DnsSocket<'_>) -> Found {
        let mut pending = false;
        for query in self.queries.iter_mut() {
            let Some(q) = *query else { continue };
            match socket.get_query_result(q) {
                Err(GetQueryResultError::Pending) => pending = true,
                Ok(addrs) => {
                    *query = None;
                    match first_v4(&addrs) {
                        Some(ip) => return Found::Address(ip),
                        None => self.failed = true,
                    }
                }
                Err(_) => {
                    *query = None;
                    self.failed = true;
                }
            }
        }
        if pending && !self.failed {
            Found::Pending
        } else {
            Found::Failed
        }
    }

    /// Free the slot of every query not read.
    pub fn cancel(&mut self, socket: &mut DnsSocket<'_>) {
        for query in self.queries.iter_mut() {
            if let Some(q) = query.take() {
                socket.cancel_query(q);
            }
        }
    }
}

/// The first IPv4 address of an answer, if it is not 0.0.0.0.
pub fn first_v4(addrs: &[IpAddress]) -> Option<[u8; 4]> {
    addrs.iter().find_map(|a| match a {
        IpAddress::Ipv4(v4) if v4.octets() != [0, 0, 0, 0] => Some(v4.octets()),
        _ => None,
    })
}
