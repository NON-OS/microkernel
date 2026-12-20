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

//! Directory wire constants (`NYMD`, 128-byte header, 76-byte nodes, at most 512),
//! four route hops, and the `Node`, `Role` and error and status types.

use super::tls_entry::TlsEntry;

pub const DIR_MAGIC: [u8; 4] = *b"NYMD";
pub const DIR_VERSION: u8 = 1;
pub const DIR_HEADER_LEN: usize = 128;
/// How many nodes the store holds.
///
/// Sized to carry the whole active set with room for it to grow, not to
/// ration it. The active sets are 60 mix, 180 entry and 179 exit, and a node
/// is 76 bytes on the wire, so the entire network is under 40 KB. Holding a
/// prefix of it instead would mean every client routed through the same few
/// gateways, which is a smaller crowd to hide in for no saving worth having.
pub const NODE_CAP: usize = 512;
/// A node record on the wire. Its last two bytes are the clear WebSocket port
/// of a gateway, which is no longer dialled, so the reader passes them by and
/// the layout of a signed directory stays as it was.
pub const NODE_WIRE_LEN: usize = 76;
/// Hops a header holds a layer for: one per mix layer, then the gateway the
/// packet leaves by. Five nodes carry a packet, but the entry of the client
/// gateway is handed it directly and only forwards it, so it is not one of
/// these.
pub const ROUTE_HOPS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    EntryGateway,
    Mix,
    ExitGateway,
}

#[derive(Clone, Copy)]
pub struct Node {
    pub role: Role,
    pub layer: u8,
    pub delay_ms: u16,
    pub ip: [u8; 4],
    /// Where a packet is routed to. This is the address a header names, so
    /// it is the mix port even for a gateway.
    pub port: u16,
    pub identity: [u8; 32],
    pub packet_key: [u8; 32],
    /// Where a gateway holds sessions over TLS, and the name its certificate
    /// carries. Only the live directory names one; every other source leaves
    /// it empty, and such a gateway is not dialled over TLS.
    pub tls: Option<TlsEntry>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TopologyError {
    BadLength,
    BadMagic,
    BadVersion,
    BadTime,
    BadSignature,
    Clock,
    Empty,
    NoAuthority,
    Stale,
    TooLarge,
    UntrustedAuthority,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    Empty,
    Expired,
    MissingHop,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TopologyStatus {
    Missing,
    Ready,
    Expired,
    Clock,
    UntrustedAuthority,
}
