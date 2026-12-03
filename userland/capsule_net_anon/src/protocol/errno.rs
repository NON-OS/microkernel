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

//! Every way net.anon refuses, one value per cause.

pub const E_OK: u16 = 0;
pub const E_BAD_MAGIC: u16 = 1;
pub const E_BAD_VERSION: u16 = 2;
pub const E_BAD_OP: u16 = 3;
pub const E_BAD_LEN: u16 = 4;
pub const E_NO_TCP: u16 = 5;
pub const E_NO_DIRECTORY: u16 = 6;
/// A consensus was read but nothing in it can fill one of the three positions.
/// Distinct from E_NO_DIRECTORY: a different fault with a different fix.
pub const E_NO_PATH: u16 = 7;
pub const E_NO_LINK: u16 = 8;
pub const E_TABLE_FULL: u16 = 9;
pub const E_NO_CIRCUIT: u16 = 10;
pub const E_NO_STREAM: u16 = 11;
pub const E_RX_EMPTY: u16 = 14;
pub const E_STREAM_CLOSED: u16 = 15;
pub const E_DIRECTORY_STALE: u16 = 18;
/// Send window closed. The caller waits for a SENDME, it is not a failure.
pub const E_WOULD_BLOCK: u16 = 20;
/// The host ends in `.onion` but is not a valid onion address.
pub const E_BAD_ONION: u16 = 21;
/// Another caller gave the client authorization key held for that service.
pub const E_KEY_HELD: u16 = 22;
/* 23, 24 and 25 answered for Tor's short names, which Tor does not have;
 * they are not given to anything else. */
/// No exit in the consensus lets the stream's port out, or every one that
/// does refused it this boot: no circuit built later would carry it.
pub const E_NO_EXIT: u16 = 26;
/// Tor is unavailable: the bootstrap missed its deadline, no guard can be
/// reached, the directory has expired, or the network requires a newer
/// client. The body is one byte, the reason (manager/availability.rs, Why).
/// Not worth asking again at once, unlike E_NO_DIRECTORY: the caller should
/// say Tor is unavailable and why, and never carry on by another route.
pub const E_UNAVAILABLE: u16 = 27;
/// A caller without Network whose guest family holds no grant here, or a
/// grant asked for and refused (server/grant.rs). Not worth asking again.
pub const E_NOT_GRANTED: u16 = 28;
