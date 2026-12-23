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

//! Error codes net.sockets puts in a reply header, 0 through 19.

pub const E_OK: u16 = 0;
pub const E_BAD_MAGIC: u16 = 1;
pub const E_BAD_VERSION: u16 = 2;
pub const E_BAD_OP: u16 = 3;
pub const E_BAD_LEN: u16 = 4;
pub const E_NO_HANDLE: u16 = 5;
pub const E_NO_TRANSPORT: u16 = 6;
pub const E_TABLE_FULL: u16 = 7;
pub const E_BAD_FAMILY: u16 = 8;
pub const E_BAD_KIND: u16 = 9;
pub const E_NOT_BOUND: u16 = 10;
pub const E_NOT_CONNECTED: u16 = 12;
pub const E_ALREADY_BOUND: u16 = 13;
pub const E_BAD_ADDR: u16 = 14;
/// A connect by name on a mixnet socket. Its frames carry an address, not a
/// name, and resolving the name here would send it to net.dns in the clear.
pub const E_NAME_REFUSED: u16 = 15;
/// A datagram BIND net.udp refused because the chosen network is not
/// Direct: a bound port takes datagrams in from anyone, in the clear. The
/// code of E_NAME_REFUSED, as both are the chosen network refusing traffic
/// in the clear, EACCES to every runtime; never NO_TRANSPORT, which a BIND
/// reports as a port in use.
pub const E_ROUTE_REFUSED: u16 = E_NAME_REFUSED;
/// A connect by name whose lookup net.dns could not make: it did not answer,
/// or it said no upstream server answered it. Not a name that has no
/// address (that is E_BAD_ADDR): no DNS server is reachable, so every name
/// fails the same way until the network comes back.
pub const E_NO_DNS: u16 = 16;
/// A WATCH naming a waiter thread outside the process of the caller.
pub const E_BAD_WAITER: u16 = 17;
/// A stream read that found nothing queued on a connection that is still
/// open: nothing has arrived yet. Not the end of the stream, which is a read
/// answered E_OK with no bytes.
pub const E_RX_EMPTY: u16 = 18;
/// A loopback connect to a port no loopback listener holds, or to one whose
/// backlog is full: nothing on this machine takes it (ECONNREFUSED).
pub const E_CONN_REFUSED: u16 = 19;
