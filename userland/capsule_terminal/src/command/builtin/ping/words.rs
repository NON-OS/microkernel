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

//! What `ping` says when it cannot ping, in plain words: what happened and,
//! where there is one, what to do. Kept to bytes so the host proofs read the
//! lines unchanged.

/// No name lookup service on this boot.
pub const NO_LOOKUP: &[u8] =
    b"ping: names cannot be looked up on this boot; ping an address instead";
/// The network's name server did not answer in time.
pub const LOOKUP_SILENT: &[u8] = b"ping: the network's name server did not answer";
/// The name server answered without an address, as for a name with only an
/// IPv6 one.
pub const NO_ADDRESS: &[u8] = b"ping: the name server gave no IPv4 address for that name. \
This system uses IPv4; IPv6 isn't supported yet.";
/// The name does not exist.
pub const UNKNOWN: &[u8] = b"ping: no computer has that name; check the spelling";
/// No network service to send from on this boot.
pub const NO_NETWORK: &[u8] = b"ping: the network is not running on this boot";
/// The network is still coming up.
pub const NOT_READY: &[u8] = b"ping: the network is not ready yet; try again in a moment";
/// No way out of this network to the address.
pub const NO_ROUTE: &[u8] = b"ping: there is no way to reach that address from this network";
/// Nothing on this network answered for the address or its router.
pub const UNREACHABLE: &[u8] = b"ping: nothing on this network answered for that address";
/// One ping went unanswered.
pub const NO_REPLY: &[u8] = b"no reply in time";
/// The ping could not be handed to the network.
pub const SEND_FAILED: &[u8] = b"ping: the ping could not be sent";
