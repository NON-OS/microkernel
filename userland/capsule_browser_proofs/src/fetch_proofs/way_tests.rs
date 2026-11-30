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

//! Each connection leaves the way its own host needs: a .onion address
//! through net.anon whatever the reader chose, or not at all; everything of
//! a .onion page through net.anon; direct only on a page whose network is
//! Direct. On the old browser every request took the reader's network, so
//! an onion address went to the Nym mixnet, or to net.dns in the clear.

use crate::browser::net::mixnet::{Network, Routes, Way};
use nonos_route_link::{Proxy, ONION_NEEDED};

const NYM: u32 = 41;
const ANON: u32 = 42;
const ONION: &str = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcd.onion";
const ALL: [Network; 3] = [Network::Direct, Network::Nym, Network::Tor];

fn page(host: &str, chosen: Network, nym: u32, anon: u32) -> Routes {
    Routes::for_page(host, chosen, nym, anon)
}

#[test]
fn an_onion_address_goes_through_net_anon_whatever_the_choice() {
    for chosen in ALL {
        let r = page("example.org", chosen, NYM, ANON);
        let service = Way::Proxy { net: Network::Tor, port: ANON, proxy: Proxy::OnionService };
        assert_eq!(r.way(ONION), service, "{chosen:?}");
        assert_eq!(r.way("search.onion"), service, "{chosen:?}: net.anon refuses a bad one");
        // Anyone's suffix names no service now: an ordinary host, on the choice.
        assert_eq!(r.way("search.anyone"), page("example.org", chosen, NYM, ANON).way("b.org"));
    }
}

#[test]
fn an_onion_address_with_net_anon_down_is_refused_never_sent_elsewhere() {
    for chosen in ALL {
        let r = page("example.org", chosen, NYM, 0);
        assert_eq!(r.way(ONION), Way::Refused(ONION_NEEDED), "{chosen:?}");
        assert_eq!(r.way("search.onion."), Way::Refused(ONION_NEEDED), "{chosen:?}");
    }
}

#[test]
fn everything_an_onion_page_asks_for_leaves_through_net_anon() {
    for chosen in ALL {
        let r = page(ONION, chosen, NYM, ANON);
        assert_eq!(r.page, Network::Tor);
        let exit = Way::Proxy { net: Network::Tor, port: ANON, proxy: Proxy::Tor };
        assert_eq!(r.way("cdn.example.org"), exit, "{chosen:?}: its clearnet image too");
        assert!(!r.direct(chosen), "{chosen:?}: nothing direct from an onion page");
    }
}

#[test]
fn a_clearnet_page_keeps_the_readers_network() {
    let nym = Way::Proxy { net: Network::Nym, port: NYM, proxy: Proxy::Nym };
    assert_eq!(page("a.org", Network::Nym, NYM, ANON).way("b.org"), nym);
    let tor = Way::Proxy { net: Network::Tor, port: ANON, proxy: Proxy::Tor };
    assert_eq!(page("a.org", Network::Tor, NYM, ANON).way("b.org"), tor);
    assert_eq!(page("a.org", Network::Direct, NYM, ANON).way("b.org"), Way::Direct);
}

#[test]
fn a_private_choice_whose_service_is_down_is_refused() {
    let r = page("a.org", Network::Nym, 0, ANON);
    assert_eq!(r.way("b.org"), Way::Refused(Network::Nym.absent()));
    let r = page("a.org", Network::Tor, NYM, 0);
    assert_eq!(r.way("b.org"), Way::Refused(Network::Tor.absent()));
}

#[test]
fn direct_is_taken_only_on_a_direct_page_of_a_reader_who_chose_it() {
    for host in ["a.org", ONION, "search.onion"] {
        for chosen in ALL {
            for (nym, anon) in [(0, 0), (NYM, 0), (0, ANON), (NYM, ANON)] {
                let r = page(host, chosen, nym, anon);
                for target in ["b.org", ONION, "x.onion", "10.0.2.2"] {
                    if r.way(target) == Way::Direct {
                        assert_eq!(chosen, Network::Direct, "{host} {target}");
                        assert!(!target.ends_with(".onion") && !host.ends_with(".onion"));
                    }
                }
                assert_eq!(
                    r.direct(chosen),
                    chosen == Network::Direct && !host.ends_with(".onion")
                );
                assert!(!r.direct(Network::Nym), "a reader who moved on is not sent direct");
            }
        }
    }
}

#[test]
fn a_refusal_is_worded_for_the_way_that_was_refused() {
    let nym = Way::Proxy { net: Network::Nym, port: NYM, proxy: Proxy::Nym };
    assert_eq!(nym.refused(4), "The Nym mixnet has no exit for this destination.");
    let service = Way::Proxy { net: Network::Tor, port: ANON, proxy: Proxy::OnionService };
    assert_eq!(service.refused(4), Proxy::OnionService.refused(4));
    assert!(service.refused(4).starts_with("no descriptor answers for that .onion address"));
}

#[path = "way_open_tests.rs"]
mod open_tests;
