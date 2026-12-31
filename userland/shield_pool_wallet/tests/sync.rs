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

//! A session reads a pool from the logs a node returns: payments, a
//! transfer that inserts them, a private payment to another wallet, across
//! pages, and every reply that is not the history of the pool stops it.

mod support;

use shield_pool_wallet::Stop;
use shielded_pool_core::keys::Address;
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use support::world::{held, paid_pool, settles, TOKEN};

#[test]
fn payments_are_pending_until_a_transfer_inserts_them() {
    let (mut node, mut alice, _) = paid_pool();
    let read = alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!((read.head, read.events), (12_000, 4));
    assert_eq!(alice.held(), [held(ETH, 0, 12, 2), held(TOKEN, 0, 9, 1)]);
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap().events, 1);
    assert_eq!(alice.held(), [held(ETH, 12, 0, 2), held(TOKEN, 9, 0, 1)]);
}

#[test]
fn a_private_payment_reaches_the_other_wallet_and_leaves_the_change() {
    let (mut node, mut alice, mut bob) = paid_pool();
    alice.sync(&mut node, &|_, _| {}).unwrap();
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    let to = Address::parse(&bob.address().unwrap()).unwrap();
    settles(&mut node, 30_000, &alice, ETH, Action::Send { to, units: 4 });
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.held(), [held(ETH, 8, 0, 2), held(TOKEN, 9, 0, 1)]);
    // Bob reads the whole history at once, from his words alone.
    let read = bob.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(read.events, 6);
    assert_eq!(bob.held(), [held(ETH, 7, 0, 2)]);
}

#[test]
fn the_pages_are_told_and_a_second_sync_reads_only_what_is_new() {
    let (mut node, mut alice, _) = paid_pool();
    let seen = std::cell::RefCell::new(Vec::new());
    alice.sync(&mut node, &|block, head| seen.borrow_mut().push((block, head))).unwrap();
    assert_eq!(*seen.borrow(), [(10_004, 12_000), (12_000, 12_000)]);
    assert_eq!(node.asked.len(), 8);
    node.asked.clear();
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap().events, 0);
    assert_eq!(node.asked, ["eth_blockNumber", "eth_call", "eth_call", "eth_blockNumber"]);
}

#[test]
fn a_node_that_stops_answering_keeps_the_pages_read_and_the_rest_is_read_later() {
    let (mut node, mut alice, _) = paid_pool();
    node.fail_at = Some(5);
    let stop = alice.sync(&mut node, &|_, _| {}).unwrap_err();
    assert_eq!(stop, Stop::Chain(String::from("the circuit closed")));
    assert_eq!(alice.held(), [held(ETH, 0, 5, 1), held(TOKEN, 0, 9, 1)]);
    node.fail_at = None;
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap().events, 1);
    assert_eq!(alice.held(), [held(ETH, 0, 12, 2), held(TOKEN, 0, 9, 1)]);
}

#[test]
fn what_reached_a_wallet_is_listed_without_its_change_and_forgotten_with_the_view() {
    let (mut node, mut alice, mut bob) = paid_pool();
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert!(alice.received().0.is_empty(), "a payment not in the tree is not listed");
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    let to = Address::parse(&bob.address().unwrap()).unwrap();
    settles(&mut node, 30_000, &alice, ETH, Action::Send { to, units: 4 });
    alice.sync(&mut node, &|_, _| {}).unwrap();
    let row = |r: &shield_pool_wallet::Received| (r.asset, r.units, r.block, r.public);
    let got: Vec<_> = alice.received().0.iter().map(row).collect();
    assert_eq!(got.len(), 3, "the two ETH payments and the token, no change");
    assert!(got.iter().all(|g| g.2 == 12_001 && g.3));
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.received().0.len(), 3, "a second read lists nothing twice");
    bob.sync(&mut node, &|_, _| {}).unwrap();
    let last = bob.received().0.last().map(row);
    assert_eq!(last, Some((ETH, 4, 30_000, false)));
}

#[test]
fn a_node_that_serves_narrow_pages_is_read_in_them_and_reads_the_same() {
    let (mut node, mut alice, _) = paid_pool();
    node.widest = Some(1_000);
    let read = alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!((read.head, read.events), (12_000, 4));
    assert_eq!(alice.held(), [held(ETH, 0, 12, 2), held(TOKEN, 0, 9, 1)]);
}

#[test]
fn a_node_that_refuses_every_page_is_said_to_refuse() {
    let (mut node, mut alice, _) = paid_pool();
    node.widest = Some(10);
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap_err(), Stop::Refused);
    // One page of each width, then no more: a refusal is not asked past.
    assert_eq!(node.asked.iter().filter(|m| *m == "eth_getLogs").count(), 2);
    node.widest = None;
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap().events, 4);
}
