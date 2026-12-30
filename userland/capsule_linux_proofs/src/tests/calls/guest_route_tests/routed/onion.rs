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

//! A stream to a Tor onion service while the network is Nym: refused at
//! once by its reason, never handed to a mixnet exit that cannot reach it.

use crate::linux::net::routed::onion::{is_onion, ON_NYM};

#[test]
fn an_onion_host_is_known_by_its_last_label() {
    for host in [
        &b"abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuvwx.onion"[..],
        b"relay.example.ONION",
        b"x.onion.",
    ] {
        assert!(is_onion(host), "{}", String::from_utf8_lossy(host));
    }
    for host in [
        &b"onion"[..],
        b".onion",
        b"onion.example.com",
        b"smp11.simplex.im",
        b"example.onions",
        b"",
    ] {
        assert!(!is_onion(host), "{}", String::from_utf8_lossy(host));
    }
}

#[test]
fn the_nym_open_refuses_an_onion_host_before_it_asks_net_socks5() {
    let nym = include_str!("../../../../../../capsule_linux/src/linux/net/routed/nym.rs");
    let check =
        nym.find("is_onion(&dest.host)").expect("the Nym open asks whether the host is an onion");
    let opening = nym.find("RouteOpening::begin_on").expect("the Nym open begins on net.socks5");
    assert!(check < opening, "the refusal comes before any opening");
    assert!(ON_NYM.contains("Tor only") && ON_NYM.contains("Nym"), "{ON_NYM}");
}
