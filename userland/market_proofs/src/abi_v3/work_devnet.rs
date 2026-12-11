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
//! The install gate against the answers of the chain: listingOf and orderOf
//! as a local anvil fork of mainnet returned them after a paid install
//! (fixtures/devnet_work_reads.txt), recorded against the Solidity reference
//! in nox/package/contracts. That reference is never deployed, and the
//! devnet scripts that produced the fixture are no longer in the tree; the
//! deployable set is planned by nox/vyper/tools/deploy_plan.py. Nothing here
//! was typed by hand but the values the recorded run listed and bought with.

use nonos_marketplace_abi::{work_verdict, MarketplaceEntry as E, Ownership, SettleMode};
use nonos_marketplace_abi::{WorkListing, WorkOrder, WorkVerdict, ORDER_PAID, WORK_PAID};

use super::fixtures::sold;

const READS: &str = include_str!("fixtures/devnet_work_reads.txt");
const NOW: u64 = 1_800_000_000;
/// The price of the recorded listing, 25 NOX.
const PRICE: u128 = 25_000_000_000_000_000_000;
/// keccak256("install"), the unit the recorded listing used.
const UNIT: &str = "a664b566d5222344936e9116a24fc8f22ccb3fe87041e4fcddb461709eb5c6f3";
/// The second local account, the listing owner and payout.
const PAYOUT: &str = "70997970c51812dc3a010c7d01b50e0d17dc79c8";
/// The third local account, the buyer.
const BUYER: &str = "3c44cdddb6a900fa2b585dd299e03d12fa4293bc";

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn field(name: &str) -> Vec<u8> {
    let line = READS.lines().find(|l| l.split(' ').next() == Some(name)).unwrap();
    hex(line.split(' ').nth(1).unwrap())
}

fn words(name: &str) -> Vec<[u8; 32]> {
    field(name).chunks(32).map(|c| c.try_into().unwrap()).collect()
}

fn word(name: &str) -> [u8; 32] {
    field(name).try_into().unwrap()
}

fn read() -> (WorkListing, WorkOrder) {
    let l = WorkListing::from_words(&words("listing_words"), NOW).unwrap();
    let o = WorkOrder::from_words(&words("order_words"), NOW).unwrap();
    (l, o)
}

/// The catalogue entry a publisher would write for that listing.
fn entry() -> E {
    let (l, _) = read();
    let mut e = sold().entries[0].clone();
    let c = e.commerce.as_mut().unwrap();
    (c.settle_mode, c.unit_price, c.unit, c.payee) = (SettleMode::Work, l.price, l.unit, l.payout);
    c.bond_id = word("listing");
    e
}

#[test]
fn the_devnets_listing_and_order_read_as_listed_and_bought() {
    let (l, o) = read();
    let payout: [u8; 20] = hex(PAYOUT).try_into().unwrap();
    let buyer: [u8; 20] = hex(BUYER).try_into().unwrap();
    assert_eq!((l.price_model, l.price, l.payout, l.active), (WORK_PAID, PRICE, payout, true));
    assert_eq!(l.unit.to_vec(), hex(UNIT));
    assert_eq!(
        (o.listing_id, o.buyer, o.state, o.price),
        (word("listing"), buyer, ORDER_PAID, PRICE)
    );
    assert_eq!(word("buyer")[12..], buyer, "the Purchased log names the same buyer");
}

#[test]
fn the_gate_lets_the_buyer_install_and_nobody_else() {
    let (l, o) = read();
    let e = entry();
    let buyer: [u8; 20] = hex(BUYER).try_into().unwrap();
    let mine = Ownership::Owned { order: o, buyer };
    assert_eq!(work_verdict(&e, Some(&l), mine, NOW), WorkVerdict::Bought);
    let theirs = Ownership::Owned { order: o, buyer: [0x99; 20] };
    assert_eq!(work_verdict(&e, Some(&l), theirs, NOW), WorkVerdict::NotBought);
    let mut other = entry();
    other.commerce.as_mut().unwrap().bond_id = word("order");
    assert_eq!(work_verdict(&other, Some(&l), mine, NOW), WorkVerdict::NotBought);
}
