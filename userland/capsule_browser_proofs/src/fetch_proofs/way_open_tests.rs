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

//! The fetch machine on those ways: an onion address refused before a socket
//! opens, a refusal said in route_link's words, and Tor's budget kept.

use super::super::fetch_fixtures::{step, url_of};
use super::super::fetch_wire::FakeWire;
use super::{page, ANON, NYM, ONION};
use crate::browser::fetch::open::open;
use crate::browser::fetch::types::Phase;
use crate::browser::net::mixnet::{Network, Way};
use nonos_route_link::{Proxy, ONION_NEEDED};

#[test]
fn an_onion_address_is_refused_before_a_socket_opens() {
    let mut w = FakeWire::at(0);
    w.routes = Some(page("example.org", Network::Direct, NYM, 0));
    let got = open(&mut w, url_of("http://search.onion/"), None);
    assert_eq!(got.err(), Some(ONION_NEEDED));
    assert!(w.ways.is_empty() && w.opened.is_empty(), "nothing opened, nothing resolved");
    assert_eq!(w.resolves, 0);
}

#[test]
fn a_refused_onion_address_says_why_in_route_links_words() {
    let mut w = FakeWire::at(0);
    w.routes = Some(page("search.onion", Network::Nym, NYM, ANON));
    let mut f = open(&mut w, url_of("http://search.onion/"), None).expect("open");
    assert_eq!(
        w.ways,
        vec![Way::Proxy { net: Network::Tor, port: ANON, proxy: Proxy::OnionService }]
    );
    step(&mut w, &mut f);
    w.deliver(f.handle, &[5, 0]);
    step(&mut w, &mut f);
    assert_eq!(f.phase, Phase::SocksConnect);
    w.deliver(f.handle, &[5, 4, 0, 1, 0, 0, 0, 0, 0, 0]);
    step(&mut w, &mut f);
    assert_eq!(f.error, Some(Proxy::OnionService.refused(4)));
}

#[test]
fn an_tor_fetch_keeps_tors_budget_on_a_nym_page() {
    let mut w = FakeWire::at(0);
    w.routes = Some(page("example.org", Network::Nym, NYM, ANON));
    let mut f = open(&mut w, url_of(&format!("http://{ONION}/")), None).expect("open");
    assert_eq!(f.way.network(), Network::Tor);
    step(&mut w, &mut f);
    w.advance(30_001);
    step(&mut w, &mut f);
    assert_eq!(f.error, Some("timed out"));
}
