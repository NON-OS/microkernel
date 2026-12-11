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

//! The routes the wallet holds: Nym, Tor or none, and no Direct to hold for
//! any public network. A `dev-chain` build adds Local, the one route of
//! Local dev chain.

use super::private_route::WAITING;
use super::Route;

/* Every route a wallet field, argument or status carries. Route link
 * Direct has no case here, so no wallet code can take or show one for a
 * public network. */
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WalletRoute {
    /* Through net.socks5 or net.anon, at this port. */
    Nym(u32),
    Anon(u32),
    /// No route the wallet may take, and why.
    Down(&'static str),
    /// Local dev chain (P5, a `dev-chain` build only): its one RPC name,
    /// which route link dials directly at the address the boot lane
    /// forwards, and refuses any other name on (`step/open.rs`).
    #[cfg(feature = "dev-chain")]
    Local,
}

impl WalletRoute {
    /// The one way in from route link. A Direct handed in by mistake is no
    /// route: it opens nothing and the wallet waits for Nym or Tor.
    pub fn from_link(route: Route) -> WalletRoute {
        match route {
            Route::Nym(port) => WalletRoute::Nym(port),
            Route::Anon(port) => WalletRoute::Anon(port),
            Route::Down(why) => WalletRoute::Down(why),
            Route::Direct => WalletRoute::Down(WAITING),
        }
    }

    /// The route link stream APIs take, or None when there is no route.
    pub fn link(self) -> Option<Route> {
        match self {
            WalletRoute::Down(_) => None,
            other => Some(other.described()),
        }
    }

    /// The route in a sentence, as route link words it (`described`).
    pub fn name(self) -> &'static str {
        self.described().name()
    }

    /// A word for a status line, as route link words it.
    pub fn label(self) -> &'static str {
        self.described().label()
    }

    /// How long a read waits for the far end, as route link sets it; for
    /// Local, the wait of the host node behind the boot lane.
    pub fn patience_ms(self) -> u64 {
        #[cfg(feature = "dev-chain")]
        if self == WalletRoute::Local {
            return LOCAL_PATIENCE_MS;
        }
        self.described().patience_ms()
    }

    fn described(self) -> Route {
        match self {
            WalletRoute::Nym(port) => Route::Nym(port),
            WalletRoute::Anon(port) => Route::Anon(port),
            WalletRoute::Down(why) => Route::Down(why),
            #[cfg(feature = "dev-chain")]
            WalletRoute::Local => Route::Direct,
        }
    }
}

/* The first answer of the host node behind the boot lane: a local anvil
 * answers at once, so this bounds only a node that is not there. */
#[cfg(feature = "dev-chain")]
const LOCAL_PATIENCE_MS: u64 = 10_000;
