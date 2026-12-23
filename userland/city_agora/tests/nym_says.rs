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
//! The words of the Agora panel for the reply codes of net.nym: each code is net.nym
//! own, read from its source, and "refused" is said only where net.nym says
//! no.

use city_agora::nym_says::*;

const ERRNO: &str = include_str!("../../capsule_net_nym/src/protocol/errno.rs");

fn net_nyms(name: &str) -> u16 {
    let line = ERRNO
        .lines()
        .find(|l| l.starts_with(&format!("pub const {name}: u16 = ")))
        .unwrap_or_else(|| panic!("net.nym has no {name}"));
    line.rsplit(' ').next().unwrap().trim_end_matches(';').parse().unwrap()
}

#[test]
fn every_code_is_net_nyms_own() {
    for (name, ours) in [
        ("E_OK", E_OK),
        ("E_NO_TCP", E_NO_TCP),
        ("E_NO_GATEWAY", E_NO_GATEWAY),
        ("E_TABLE_FULL", E_TABLE_FULL),
        ("E_NO_SESSION", E_NO_SESSION),
        ("E_CRYPTO", E_CRYPTO),
        ("E_RX_EMPTY", E_RX_EMPTY),
        ("E_NO_TOPOLOGY", E_NO_TOPOLOGY),
        ("E_NO_CREDENTIAL", E_NO_CREDENTIAL),
        ("E_NO_ROUTE", E_NO_ROUTE),
        ("E_CREDENTIAL_EXPIRED", E_CREDENTIAL_EXPIRED),
        ("E_GATEWAY_PROTO", E_GATEWAY_PROTO),
        ("E_PERM", E_PERM),
        ("E_BUSY", E_BUSY),
    ] {
        assert_eq!(ours, net_nyms(name), "{name}");
    }
}

#[test]
fn a_mixnet_not_reached_is_not_called_refused() {
    for code in [E_NO_TCP, E_NO_GATEWAY, E_NO_TOPOLOGY, 16, 22] {
        assert!(!says(code).contains("refused"), "{code}: {}", says(code));
    }
    assert_eq!(says(E_NO_GATEWAY), "no mixnet gateway has been reached yet");
}

#[test]
fn only_a_no_from_net_nym_is_called_refused() {
    assert!(says(E_PERM).contains("refused"));
    assert_eq!(says(E_BUSY), "another app is using the mixnet");
    assert!(says(999).contains("does not know"));
    let all: Vec<_> = (1..=24).filter(|c| *c != E_RX_EMPTY).map(says).collect();
    assert_eq!(all.iter().filter(|w| w.contains("refused")).count(), 1);
}

/* The panel once said "net.nym has no session free": the service's name,
 * which a person never meets. It says the mixnet instead. */
#[test]
fn no_word_names_the_service() {
    for code in (1..=30).filter(|c| *c != E_RX_EMPTY) {
        assert!(!says(code).contains("net.nym"), "{code}: {}", says(code));
    }
}
