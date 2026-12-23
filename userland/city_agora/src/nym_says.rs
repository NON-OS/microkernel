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
        1..=4 => "the mixnet service could not read the City's request",
        E_NO_TCP => "there is no network yet to reach the mixnet",
        E_NO_GATEWAY => "no mixnet gateway has been reached yet",
        E_TABLE_FULL => "the mixnet has no room for another session",
        E_NO_SESSION => "the mixnet lost this City's session",
        E_CRYPTO => "a message could not be sealed or opened",
        E_NO_TOPOLOGY => "the list of mixnet nodes has not come yet",
        E_NO_CREDENTIAL => "no mixnet gateway has let this machine in",
        E_NO_ROUTE => "there is no way through the mixnet to that City",
        E_CREDENTIAL_EXPIRED => "the mixnet gateway's entry ran out",
        E_GATEWAY_PROTO => "a mixnet gateway answered wrongly",
        16..=22 => "the list of mixnet nodes could not be read or trusted",
        E_PERM => "the mixnet refused: the City is not allowed to use it",
        E_BUSY => "another app is using the mixnet",
        _ => "the mixnet failed for a reason the City does not know",
    }
}
