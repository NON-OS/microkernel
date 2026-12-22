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

//! The reasons Tor is unavailable, by the wire values a caller is told.

/// Why Tor is unavailable. The numbers are wire values (OP_STATUS, and the
/// body of E_UNAVAILABLE) and are never reused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Why {
    /// net.core says the machine has no network.
    NetworkDown = 1,
    /// No directory authority answered.
    NoAuthority = 2,
    /// Authorities answered, but not enough of them signed what they served.
    NoQuorum = 3,
    /// The network requires a newer client than this one (a consensus
    /// method or a subprotocol this client does not speak).
    Outdated = 4,
    /// The directory is in hand, but no guard could be reached.
    NoGuard = 5,
    /// The directory in hand has expired and no newer one could be fetched.
    Stale = 6,
    /// A whole consensus is in hand and verified, but no path can be drawn
    /// from it: no relay may fill one of the three positions under its
    /// weights and the family and subnet rules (no_path_rule.rs). Not
    /// NoGuard: the guards may be there, and the reason would send a reader
    /// to look at the wrong thing.
    NoPath = 7,
}

impl Why {
    /// The word the serial marker and a log name it by.
    pub fn word(self) -> &'static [u8] {
        match self {
            Why::NetworkDown => b"network-down",
            Why::NoAuthority => b"no-authority",
            Why::NoQuorum => b"no-quorum",
            Why::Outdated => b"outdated",
            Why::NoGuard => b"no-guard",
            Why::Stale => b"stale",
            Why::NoPath => b"no-path",
        }
    }
}
