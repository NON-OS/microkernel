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

//! The list of what reached an account: only its own notes, public and
//! private apart, its change left out, and nothing in it but the asset, the
//! amount, the block, the way and the leaf.

use shield_wire::{field, SERVICE};
use shielded_pool_core::keys::Address;
use shielded_pool_core::transfer::Action;

use super::super::pool_session::{self, GATE};
use super::super::pool_world_test::{open, World, ALICE, BOB};
use super::pool_received;

/// Two public payments to Alice and one to Bob; Alice pays Bob 4 units.
fn world() -> World {
    let mut w = World::default();
    let (mut alice, bob) = (open(ALICE), open(BOB));
    w.pays(6, &alice, 5);
    w.pays(7, &bob, 9);
    w.pays(8, &alice, 7);
    w.settles(9, &mut alice, Action::Insert);
    let to = Address::parse(&bob.address().expect("an address")).expect("parses");
    w.settles(10, &mut alice, Action::Send { to, units: 4 });
    w
}

fn listed(words: &str) -> Vec<String> {
    let mut session = open(words);
    pool_session::remember(&session, false).expect("kept");
    let unread = pool_received().expect("a list");
    assert_eq!((field(unread.text(), "open"), field(unread.text(), "got")), (Some("1"), None));
    assert_eq!(field(unread.text(), "read_to"), None, "nothing read is not nothing received");
    session.sync(&mut world(), &|_, _| {}).expect("reads");
    pool_session::remember(&session, true).expect("kept");
    let list = pool_received().expect("a list");
    assert_eq!(field(list.text(), "older"), Some("0"));
    let read_to: Option<u64> = field(list.text(), "read_to").and_then(|n| n.parse().ok());
    assert!(read_to.is_some_and(|n| n > 10), "read past the last note's block");
    let got = list.text().lines().filter_map(|l| l.strip_prefix("got=").map(String::from));
    got.collect()
}

// One test: the open account is one for the whole service.
#[test]
fn an_account_is_told_only_what_reached_it() {
    let _gate = GATE.lock().unwrap_or_else(|e| e.into_inner());
    let eth = format!("0x{}", "00".repeat(20));
    let alice = listed(ALICE);
    assert_eq!(alice, [format!("{eth}|5||9|public|0"), format!("{eth}|7||9|public|2")]);
    let bob = listed(BOB);
    assert_eq!(bob, [format!("{eth}|9||9|public|1"), format!("{eth}|4||10|private|12")]);
    pool_session::close();
    assert_eq!(pool_received().expect("a list").text().trim_end(), "open=0");
}

/// The service asks shield_wire who calls before any op is looked at: a
/// peer that is not the wallet window is refused this one too.
#[test]
fn another_peer_is_refused() {
    let held = |name: &[u8]| (name == shield_wire::WALLETS[0]).then_some(40);
    assert!(shield_wire::from_wallet(40, held));
    for peer in [0, 1, 41] {
        assert!(!shield_wire::from_wallet(peer, held), "{peer}");
    }
    assert!(!shield_wire::WALLETS.contains(&SERVICE));
    let loop_ = include_str!("../service.rs");
    let refused = loop_.find("STATUS_DENIED").expect("a refusal");
    assert!(refused < loop_.find("dispatch(req.op").expect("the ops"), "refused first");
}
