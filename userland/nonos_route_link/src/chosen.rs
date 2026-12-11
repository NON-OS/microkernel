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

/*
 * The route this boot offers now: the network choice of the person, read and
 * mapped by nonos_route_choice, and which of the anonymity networks have
 * registered their services, as `pick` reads them. Asked for each
 * connection, so a choice changed in Settings holds from the next one on.
 */

use nonos_socket::lookup;

use crate::direct_only::direct_refused;
use crate::pick::{install_route, pick, private_only, Route};

impl Route {
    pub fn chosen() -> Route {
        Route::for_choice(nonos_route_choice::read())
    }

    /* The route for `chosen`, a choice already read: an app
     * (nonos_route_choice::read_for), as net.sockets asks for its callers. */
    pub fn for_choice(chosen: nonos_route_choice::Chosen) -> Route {
        pick(chosen, lookup(b"net.socks5"), lookup(b"net.anon"))
    }

    /* The route the RPC of a wallet takes (`private_only`): Nym or Tor, never Direct. */
    pub fn for_wallet() -> Route {
        private_only(Route::chosen(), lookup(b"net.socks5"), lookup(b"net.anon"))
    }

    /* The route the download of an install takes (`install_route`): Tor. */
    pub fn for_installs() -> Route {
        install_route(lookup(b"net.anon"))
    }
}

/*
 * Why a contact that can only leave directly must not be made now, or None
 * when Direct is the choice and it may.
 */
pub fn direct_refusal() -> Option<&'static str> {
    direct_refused(nonos_route_choice::read())
}
