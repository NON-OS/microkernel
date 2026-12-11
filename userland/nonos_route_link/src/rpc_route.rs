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

//! The route of a chain RPC in a `devnet` build (P5): those of the wallet, except for the
//! the one name of local test chain, which is dialled directly. A release build
//! has no such exception, so it does not compile this at all.

use crate::pick::Route;
use crate::stream::RouteStream;

impl Route {
    /// `self`, the route of the wallet, for `host`; Direct for the RPC of the local chain.
    pub fn for_rpc(self, host: &str) -> Route {
        if crate::devnet::is_devnet_rpc(host) {
            Route::Direct
        } else {
            self
        }
    }
}

/* Said when a name other than the local chain RPC asks for its stream. */
const NOT_DEVNET: &str = "only the local test chain RPC is dialled directly";

impl RouteStream {
    /// A direct stream to the local chain RPC, `host` exactly, at the
    /// address the boot lane forwards (`devnet::dial_at`). Any other name is
    /// refused and nothing is dialled, so a caller that holds no Direct of
    /// its own (the wallet) reaches the local chain and nothing else.
    pub fn devnet_rpc(host: &str, port: u16) -> Result<RouteStream, &'static str> {
        if !crate::devnet::is_devnet_rpc(host) {
            return Err(NOT_DEVNET);
        }
        RouteStream::connect(Route::Direct, host, port)
    }
}
