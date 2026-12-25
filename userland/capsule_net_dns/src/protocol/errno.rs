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

//! Error codes net.dns puts in a reply header, including E_NOT_DIRECT for a
//! lookup off the Direct route.

pub const E_OK: u16 = 0;
pub const E_BAD_MAGIC: u16 = 1;
pub const E_BAD_VERSION: u16 = 2;
pub const E_BAD_OP: u16 = 3;
pub const E_BAD_LEN: u16 = 4;
pub const E_TIMEOUT: u16 = 6;
pub const E_NXDOMAIN: u16 = 7;
pub const E_SERVFAIL: u16 = 8;
pub const E_NAME_INVALID: u16 = 9;
pub const E_PERM: u16 = 10;
/// A lookup refused because the chosen network of the person is not Direct: the
/// name would go to the resolver in the clear (server/lookup_route.rs). A
/// program on that route reaches the host by name through net.sockets.
pub const E_NOT_DIRECT: u16 = 12;
/// The server's reply to this query, its id and question matched, whose
/// answer could not be read: an answer that fails its check, apart from a
/// server that refused or failed the name (E_SERVFAIL).
pub const E_BAD_ANSWER: u16 = 13;
/// A lookup refused because no upstream resolver is known: the network's
/// lease named none and none was set. Nothing was sent.
pub const E_NO_RESOLVER: u16 = 14;
