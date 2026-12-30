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

//! A host of a Tor onion service, which only Tor carries: a stream to one
//! on the Nym mixnet is refused at once, by that reason, rather than sent to
//! an exit that can never reach it and answers after the whole round trip.
//! No other network is tried for it (guest_route.rs).

/// What a stream to an onion host is told while the network is Nym.
pub const ON_NYM: &str = "a .onion address is reached over Tor only, and the network chosen is Nym";

/// Whether `host` names an onion service: its last label is `onion`, in
/// any case, with or without the dot that ends a whole name.
pub fn is_onion(host: &[u8]) -> bool {
    let host = host.strip_suffix(b".").unwrap_or(host);
    host.len() > b".onion".len()
        && host[host.len() - b".onion".len()..].eq_ignore_ascii_case(b".onion")
}
