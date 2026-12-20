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

//! Entry gateways from the live directory that name a TLS entry, by index and
//! dialled on its port, and the counts of those and of exit gateways.

use super::gateway::{Gateway, Transport};
use crate::topology::{self, Node, Role};

/// An entry gateway from the live directory, by position.
///
/// Preferred over the compiled list because that list ages: operators come
/// and go, and a client that only ever dials five addresses is both easier
/// to starve and easier to recognise. The compiled list stays as the way in
/// when no directory has arrived yet.
///
/// A gateway is dialled on the port it holds TLS sessions on, not the one it
/// takes packets on, nor its clear WebSocket port. One that names no TLS
/// entry is not offered at all, so a directory of only such gateways reads
/// as empty and the compiled list is used instead.
pub fn directory_gateway(index: usize) -> Option<Gateway> {
    let nodes = topology::snapshot().ok()?;
    let node = nodes.iter().filter(|n| dialled(n)).nth(index)?;
    let tls = node.tls?;
    Some(Gateway {
        ip: node.ip,
        port: tls.port,
        stream: 0,
        transport: Transport::WebSocket,
        identity: node.identity,
        tls: Some(tls),
    })
}

/// How many entry gateways the directory offers over TLS.
pub fn directory_gateway_count() -> usize {
    match topology::snapshot() {
        Ok(nodes) => nodes.iter().filter(|n| dialled(n)).count(),
        Err(_) => 0,
    }
}

fn dialled(node: &Node) -> bool {
    node.role == Role::EntryGateway && node.tls.is_some()
}

/// How many exit gateways the directory offers. A directory with gateways but
/// no exit can build a route home yet has nowhere to leave the mixnet, so the
/// sync is not done until this is non-zero.
pub fn directory_exit_count() -> usize {
    match topology::snapshot() {
        Ok(nodes) => nodes.iter().filter(|n| n.role == Role::ExitGateway).count(),
        Err(_) => 0,
    }
}
