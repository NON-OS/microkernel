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
//! What the reply codes of net.nym mean, in words the Agora panel shows. The codes
//! are net.nym (capsule_net_nym/src/protocol/errno.rs). "Refused" is
//! said only where net.nym says no: a mixnet not reached yet, a directory
//! not read or a request it could not parse is said as what it is.

pub const E_OK: u16 = 0;
pub const E_NO_TCP: u16 = 5;
pub const E_NO_GATEWAY: u16 = 6;
pub const E_TABLE_FULL: u16 = 7;
pub const E_NO_SESSION: u16 = 8;
pub const E_CRYPTO: u16 = 9;
/// A receive with nothing delivered: not a failure.
pub const E_RX_EMPTY: u16 = 10;
pub const E_NO_TOPOLOGY: u16 = 11;
pub const E_NO_CREDENTIAL: u16 = 12;
pub const E_NO_ROUTE: u16 = 13;
pub const E_CREDENTIAL_EXPIRED: u16 = 14;
pub const E_GATEWAY_PROTO: u16 = 15;
pub const E_PERM: u16 = 23;
pub const E_BUSY: u16 = 24;

/// The words for a failing code. E_OK and E_RX_EMPTY are not failures, and
/// whoever reads a reply handles them before asking.
pub fn says(code: u16) -> &'static str {
    match code {
        1..=4 => "net.nym could not read the city's request",
        E_NO_TCP => "net.nym has no network to reach the mixnet",
        E_NO_GATEWAY => "net.nym has not reached a mixnet gateway yet",
        E_TABLE_FULL => "net.nym has no session free",
        E_NO_SESSION => "net.nym no longer knows this city's session",
        E_CRYPTO => "net.nym could not seal or open a packet",
        E_NO_TOPOLOGY => "net.nym has no mixnet directory yet",
        E_NO_CREDENTIAL => "net.nym holds no gateway credential",
        E_NO_ROUTE => "net.nym has no route to that city",
        E_CREDENTIAL_EXPIRED => "net.nym's gateway credential expired",
        E_GATEWAY_PROTO => "a mixnet gateway answered net.nym wrongly",
        16..=22 => "net.nym's mixnet directory could not be trusted or read",
        E_PERM => "net.nym refused: the city is not let use it",
        E_BUSY => "another app holds the mixnet line",
        _ => "net.nym failed for a reason this city does not know",
    }
}
