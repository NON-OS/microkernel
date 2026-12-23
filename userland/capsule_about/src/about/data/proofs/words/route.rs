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

//! The networks by name, and why a route is not established.

use nonos_route_proof::{Network, Stale};

pub fn network(n: Network) -> &'static str {
    match n {
        Network::Nym => "Nym mixnet",
        Network::Tor => "Tor",
    }
}

/// Why the route the system is set to is not established.
pub fn why(s: Stale) -> &'static str {
    match s {
        Stale::NoReport => "the transport has not reported",
        Stale::Old => "its last report is more than thirty seconds old",
        Stale::Stage(_) => "the transport is not up yet",
        Stale::DirectoryUnsigned => "too few authorities signed its directory",
        Stale::DirectoryExpired => "its directory has expired",
        Stale::NoOpenRoute => "no route is open",
        Stale::HopUnauthenticated => "a hop has not proved who it is",
    }
}
