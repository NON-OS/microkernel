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

//! Proofs that the terminal leaves only by the network the person chose,
//! never directly unless Direct is that choice, an unreadable policy store
//! included. The rule is that of nonos_route_link, held here with this proxy
//! and the ports of net.anon.

use crate::route_choice::choice;
use nonos_policy_proto::route;

use crate::route_pick::{pick, Route, NYM_DOWN, TOR_DOWN, UNREAD};

const SOCKS: u32 = 4908;
const ANON: u32 = 4911;

/// The rule the terminal leaves by is the stored choice, not which proxy is
/// up. A store that cannot be asked counts as the mixnet, the default: the
/// request goes through net.socks5 when it runs and has no route when it
/// does not. It never goes directly, which would name this machine on
/// exactly the machines whose default says not to. The rule fails closed.
#[test]
fn an_unreadable_store_is_the_mixnet_and_never_direct() {
    assert_eq!(pick(choice(None), SOCKS, ANON), Route::Nym(SOCKS));
    assert_eq!(pick(choice(None), 0, ANON), Route::Down(UNREAD), "no proxy: no route, not direct");
    assert_eq!(pick(choice(None), 0, 0), Route::Down(UNREAD));
}

#[test]
fn the_terminal_leaves_by_the_chosen_network_whichever_proxies_run() {
    for (nym, anon) in [(0, 0), (SOCKS, 0), (0, ANON), (SOCKS, ANON)] {
        /* Direct only when chosen, even with net.socks5 running, and only in
         * a build that has it: a release build takes the byte as Nym. */
        let direct = if cfg!(feature = "direct-route") {
            Route::Direct
        } else {
            pick(choice(Some(route::NYM)), nym, anon)
        };
        assert_eq!(pick(choice(Some(route::DIRECT)), nym, anon), direct);
        /* Tor through net.anon, never through Nym. */
        let tor = pick(choice(Some(route::TOR)), nym, anon);
        let want = if anon != 0 { Route::Anon(ANON) } else { Route::Down(TOR_DOWN) };
        assert_eq!(tor, want);
        /* The mixnet, or no route; a value this build does not know too. */
        for default in [Some(route::NYM), Some(200)] {
            let want = if nym != 0 { Route::Nym(SOCKS) } else { Route::Down(NYM_DOWN) };
            assert_eq!(pick(choice(default), nym, anon), want);
        }
    }
}
