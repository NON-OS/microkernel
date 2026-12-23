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

//! The replies a lookup ends with, the reading of its queries and the freeing
//! of those not read.

use smoltcp::iface::{Interface, SocketSet};
use smoltcp::socket::dns::Socket as DnsSocket;

use super::answered_by::say_answered;
use super::asks;
use super::lookups::Lookup;
use super::verdict::{combine, Found};
use crate::protocol::dns::{MAGIC_NDNS, OP_RESOLVE_A};
use crate::server::respond::reply;
use crate::state;

// Send each server the queries due by `now_ms` and not yet sent.
pub(super) fn ask(
    iface: &mut Interface,
    sockets: &mut SocketSet<'static>,
    l: &mut Lookup,
    now_ms: i64,
) {
    let Ok(name) = core::str::from_utf8(&l.name[..l.name_len]) else { return };
    let due = asks::due(l.started_ms, now_ms);
    for (socket, each) in l.dns.iter().zip(l.asks.iter_mut()) {
        if let Some(socket) = socket {
            each.ask(iface, sockets.get_mut::<DnsSocket>(*socket), name, due);
        }
    }
}

// Read each server's queries not yet read, and drop the ones read.
pub(super) fn read(sockets: &mut SocketSet<'static>, l: &mut Lookup) -> Found {
    let each = l.dns.iter().zip(l.asks.iter_mut()).enumerate();
    combine(each.map(|(server, (socket, asks))| {
        let Some(socket) = socket else { return Found::Failed };
        let found = asks.read(sockets.get_mut::<DnsSocket>(*socket));
        if let Found::Address(_) = found {
            say_answered(server);
        }
        found
    }))
}

// Free the slots of the queries not read, if their sockets are still the ones
// in use.
pub(super) fn cancel(l: &mut Lookup) {
    let (generation, dns) = (l.generation, l.dns);
    let _ = state::with_dns_at(generation, dns, |sockets| {
        for (socket, asks) in dns.iter().zip(l.asks.iter_mut()) {
            if let Some(socket) = socket {
                asks.cancel(sockets.get_mut::<DnsSocket>(*socket));
            }
        }
    });
}

pub(super) fn err(sender_pid: u32, request_id: u32, errno: u16, tx: &mut [u8]) {
    let _ = reply(sender_pid, MAGIC_NDNS, OP_RESOLVE_A, errno, request_id, &[], tx);
}
