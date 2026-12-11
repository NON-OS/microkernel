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

//! net.nym IPC op numbers, 1 (`OP_HEALTHCHECK`) to 23 (`OP_LISTEN_INBOX`).

pub const OP_HEALTHCHECK: u16 = 1;
pub const OP_SET_GATEWAY: u16 = 2;
pub const OP_OPEN_SESSION: u16 = 3;
pub const OP_SEND: u16 = 4;
pub const OP_RECV: u16 = 5;
pub const OP_COVER_TICK: u16 = 6;
pub const OP_CLOSE: u16 = 7;
pub const OP_SET_TOPOLOGY: u16 = 8;
pub const OP_SET_CREDENTIAL: u16 = 9;
pub const OP_CREATE_SURB: u16 = 10;
pub const OP_SEND_REPLY: u16 = 11;
pub const OP_SET_TIMING: u16 = 12;
pub const OP_SET_AUTHORITY: u16 = 13;
pub const OP_SYNC_DIRECTORY: u16 = 14;
pub const OP_TOPOLOGY_STATUS: u16 = 15;
/// 20 bytes: cover burst (u16), delay jitter (u16), the cover profile (u8)
/// and three reserved, the next tick (u64, uptime ms), then the profile
/// ceilings in KiB a second, out (u16) and in (u16).
pub const OP_TIMING_STATUS: u16 = 16;

/// Bind a session to a Nym destination so its traffic is sealed as Sphinx.
pub const OP_SET_DESTINATION: u16 = 17;

/// Install the Ed25519 identity the gateway handshake signs with.
pub const OP_SET_IDENTITY: u16 = 18;

/// Ask for an exit the directory published, so a client does not have to
/// carry one compiled in.
pub const OP_GET_EXIT: u16 = 19;

/// Collect everything the mixnet delivered that fits in one answer, as
/// records. One message per read made a page that arrived as sixty messages
/// cost sixty round trips through every capsule on the way to the reader.
pub const OP_RECV_BATCH: u16 = 20;

/// Choose the clock rates of the sender, or read them: a body of one byte sets
/// them (0 the low rate, 1 Nym), an empty body asks. The answer is the
/// byte now in force. Held to the same administrator as OP_SET_TIMING.
pub const OP_SET_COVER: u16 = 21;

/// The address of this client for a session: its identity, the key messages
/// to it are sealed to, and its gateway, 96 bytes. Messages other clients
/// seal to that address are delivered to the session listening for them
/// (`OP_LISTEN_INBOX`). Body: the session id.
pub const OP_ADDRESS: u16 = 22;

/// Take the mail other clients seal to the address of this client: it came
/// back on no reply block, so it names no session, and it goes to the one
/// session that asked with this. A second session asking is answered
/// `E_BUSY`; the holder closing frees it. Body: the session id.
pub const OP_LISTEN_INBOX: u16 = 23;
