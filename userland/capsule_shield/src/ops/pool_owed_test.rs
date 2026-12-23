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

//! What is asked of the pool for a wallet, what one host can make of it,
//! and the call a claim comes to.

use shield_wire::{field, fields};
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;

use super::super::pool_agree::SPLIT;
use super::super::pool_calls::pool_call;
use super::super::pool_hosts::ALONE;
use super::super::pool_session::GATE;
use super::super::pool_world_test::make::Two;
use super::super::pool_world_test::{hex, open, World, ALICE, BOB, HERE};
use super::{listed, made, pool_claim, pool_owed, LINES, NOTHING_OWED};

const OWN: [u8; 20] = [0x5e; 20];
const SECOND: [u8; 20] = [0x5f; 20];
const THIRD: [u8; 20] = [0x60; 20];
const FOREIGN: [u8; 20] = [0x77; 20];
const NOX: [u8; 20] = [0xa0; 20];

/// Alice withdraws to a foreign account, Bob to Alice's second account.
fn world() -> World {
    let mut w = World::default();
    let (mut alice, mut bob) = (open(ALICE), open(BOB));
    w.pays(6, &alice, 5);
    w.pays(7, &bob, 9);
    w.settles(9, &mut alice, Action::Insert);
    w.settles(10, &mut alice, Action::Withdraw { to: FOREIGN, units: 2 });
    w.settles(11, &mut bob, Action::Withdraw { to: SECOND, units: 3 });
    w
}

fn two(hostile: World, honest: World) -> Two {
    Two { hostile, honest, at: 0 }
}

fn lines(text: &str) -> Vec<&str> {
    fields(text, "owed").collect()
}

#[test]
fn a_payout_is_found_for_each_account_that_can_have_one() {
    let mut alice = open(ALICE);
    alice.sync(&mut world(), &|_, _| {}).expect("reads");
    let own = [OWN, SECOND, THIRD];
    let payees = alice.payees(&own, &[ETH, NOX]);
    assert_eq!(payees, [(OWN, ETH), (OWN, NOX), (SECOND, ETH), (FOREIGN, ETH)]);

    let nothing = listed(&mut two(world(), world()), &alice, &own, &[ETH, NOX]).expect("a list");
    assert!(lines(nothing.text()).is_empty());
    assert_eq!(field(nothing.text(), "asked"), Some("4"));

    let mut w = world();
    w.owed = vec![(SECOND, ETH, 3), (FOREIGN, ETH, 2), ([0x99; 20], ETH, 8)];
    let kept = listed(&mut two(w.clone(), w), &alice, &own, &[ETH, NOX]).expect("a list");
    let line = |who: [u8; 20], n: u8| format!("{}|{}|{n}", hex(&who), hex(&ETH));
    assert_eq!(lines(kept.text()), [line(SECOND, 3), line(FOREIGN, 2)]);
    assert_eq!(field(kept.text(), "more"), Some("0"));
}

/// One host that hides a payout or makes one up ends the read.
#[test]
fn hosts_that_disagree_show_and_make_nothing() {
    let mut alice = open(ALICE);
    alice.sync(&mut world(), &|_, _| {}).expect("reads");
    let mut honest = world();
    honest.owed = vec![(FOREIGN, ETH, 2)];
    let mut more = world();
    more.owed = vec![(FOREIGN, ETH, 9)];
    for hostile in [world(), more] {
        let mut hosts = two(hostile, honest.clone());
        let Err(why) = listed(&mut hosts, &alice, &[OWN], &[ETH]) else { panic!("listed") };
        assert_eq!(why, SPLIT);
        let Err(why) = made(&mut hosts, &HERE, FOREIGN, ETH) else { panic!("made") };
        assert_eq!(why, SPLIT);
    }
    assert!(ALONE.contains("Only one node"));
}

#[test]
fn a_claim_is_one_call_that_names_the_receiver_and_the_asset() {
    let _gate = GATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut w = world();
    w.owed = vec![(FOREIGN, ETH, 2)];
    let v = made(&mut two(w.clone(), w.clone()), &HERE, FOREIGN, ETH).expect("a claim");
    assert_eq!(field(v.text(), "amount"), Some("2"));
    let calls: Vec<&str> = fields(v.text(), "call").collect();
    assert_eq!(calls, [format!("{}|0|68", hex(&HERE.address))]);
    let piece = pool_call(&["0", "0"]).expect("a piece");
    // claim(address,address), as the Vyper contract names it.
    let (pad, zero) = ("0".repeat(24), "0".repeat(64));
    let want = format!("0x21c0b342{pad}{}{zero}", "77".repeat(20));
    assert_eq!(field(piece.text(), "data"), Some(want.as_str()));

    let Err(why) = made(&mut two(w.clone(), w), &HERE, OWN, ETH) else { panic!("made") };
    assert_eq!(why, NOTHING_OWED);
}

#[test]
fn an_answer_stays_under_one_message_and_counts_the_rest() {
    let mut alice = open(ALICE);
    alice.sync(&mut world(), &|_, _| {}).expect("reads");
    let assets: Vec<[u8; 20]> = (1..=70).map(|n| [n; 20]).collect();
    let mut w = world();
    w.owed = assets.iter().map(|a| (OWN, *a, u64::MAX)).collect();
    let v = listed(&mut w, &alice, &[OWN], &assets).expect("a list");
    assert_eq!((lines(v.text()).len(), field(v.text(), "more")), (LINES, Some("6")));
    assert!(v.text().len() < 12_000);
}

#[test]
fn fields_that_are_not_addresses_are_refused() {
    let (own, eth) = (hex(&OWN), hex(&ETH));
    let (own, eth) = (own.as_str(), eth.as_str());
    for bad in [&[][..], &["eth", own], &[eth, "0x77"], &["", own]] {
        assert!(pool_owed(bad).is_err(), "{bad:?}");
    }
    for bad in [&[][..], &[own], &[own, "eth"], &["0x77", eth]] {
        assert!(pool_claim(bad).is_err(), "{bad:?}");
    }
}
