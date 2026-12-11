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

//! The route of the wallet for the next connection, asked of this boot now.

use nonos_route_link::Route;

use super::wallet_route::WalletRoute;

impl WalletRoute {
    /// Route link `for_wallet` (Nym, else Tor, else no route), held in
    /// WalletRoute, which has no Direct. On Local dev chain, in a
    /// `dev-chain` build, Local: its requests never take Nym or Tor.
    pub fn for_wallet() -> WalletRoute {
        #[cfg(feature = "dev-chain")]
        if crate::wallet::chain::current().id == crate::wallet::chain::LOCAL.id {
            return WalletRoute::Local;
        }
        WalletRoute::from_link(Route::for_wallet())
    }
}
