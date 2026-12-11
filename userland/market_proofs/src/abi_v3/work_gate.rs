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
//! The Work install gate: the listing of the chain against the commerce block,
//! then the order of this machine for it (nox/package/contracts/spec/INSTALL-GATE.md).

use nonos_marketplace_abi::{bond_verdict, work_verdict, BondVerdict, MarketplaceEntry as E};
use nonos_marketplace_abi::{Ownership, SettleMode, WorkListing, WorkOrder, WorkVerdict};
use nonos_marketplace_abi::{BOND_MAX_AGE, ORDER_PAID, WORK_PAID};
use nonos_nox_config::{UNIT_INSTALL, UNIT_PROOF};

use super::fixtures::sold;

const NOW: u64 = 1_800_000_000;
const PRICE: u128 = 7_000;
const METER: [u8; 20] = [0x3C; 20];

fn entry(mode: SettleMode) -> E {
    let mut e = sold().entries[0].clone();
    let c = e.commerce.as_mut().unwrap();
    (c.settle_mode, c.unit_price, c.unit, c.bond_id) = (mode, PRICE, UNIT_INSTALL, [0x11; 32]);
    e
}

fn listing(e: &E) -> WorkListing {
    let c = e.commerce.as_ref().unwrap();
    let (unit, payout) = (c.unit, c.payee);
    WorkListing { price_model: WORK_PAID, unit, price: PRICE, payout, active: true, read_at: NOW }
}

fn owned(e: &E) -> Ownership {
    let listing_id = e.commerce.as_ref().unwrap().bond_id;
    let (state, read_at) = (ORDER_PAID, NOW - 5);
    let order = WorkOrder { listing_id, buyer: METER, state, price: PRICE, read_at };
    Ownership::Owned { order, buyer: METER }
}

#[test]
fn a_paid_order_of_the_described_listing_passes() {
    let e = entry(SettleMode::Work);
    assert_eq!(work_verdict(&e, Some(&listing(&e)), owned(&e), NOW), WorkVerdict::Bought);
    // A Work sale asks no ListingBond: views 30 and 31 read another contract.
    assert_eq!(bond_verdict(&e, None, 1, NOW), BondVerdict::NotNeeded);
    // A listing that stopped selling still installs what was bought.
    let quiet = WorkListing { active: false, ..listing(&e) };
    assert_eq!(work_verdict(&e, Some(&quiet), owned(&e), NOW), WorkVerdict::Bought);
}

#[test]
fn every_other_mode_is_not_this_gate() {
    for mode in [SettleMode::Free, SettleMode::Voucher, SettleMode::Escrow] {
        let e = entry(mode);
        assert_eq!(work_verdict(&e, None, Ownership::Unknown, NOW), WorkVerdict::NotWork);
    }
    let v2 = E { commerce: None, ..entry(SettleMode::Work) };
    assert_eq!(work_verdict(&v2, None, Ownership::Unknown, NOW), WorkVerdict::NotWork);
}

#[test]
fn a_listing_unlike_its_commerce_block_differs() {
    let e = entry(SettleMode::Work);
    let good = listing(&e);
    let v = |l: WorkListing| work_verdict(&e, Some(&l), owned(&e), NOW);
    assert_eq!(v(WorkListing { price_model: 3, ..good }), WorkVerdict::Differs);
    assert_eq!(v(WorkListing { price: PRICE + 1, ..good }), WorkVerdict::Differs);
    assert_eq!(v(WorkListing { unit: UNIT_PROOF, ..good }), WorkVerdict::Differs);
    assert_eq!(v(WorkListing { payout: [0xEE; 20], ..good }), WorkVerdict::Differs);
}

#[test]
fn old_or_missing_readings_are_unread() {
    let e = entry(SettleMode::Work);
    let l = listing(&e);
    let at = |t: u64| WorkListing { read_at: t, ..l };
    let v = |l: Option<&WorkListing>, o: Ownership| work_verdict(&e, l, o, NOW);
    assert_eq!(v(None, owned(&e)), WorkVerdict::Unread);
    assert_eq!(v(Some(&at(NOW - BOND_MAX_AGE)), owned(&e)), WorkVerdict::Bought);
    assert_eq!(v(Some(&at(NOW - BOND_MAX_AGE - 1)), owned(&e)), WorkVerdict::Unread);
    assert_eq!(v(Some(&at(NOW + 1)), owned(&e)), WorkVerdict::Unread);
    assert_eq!(v(Some(&l), Ownership::Unknown), WorkVerdict::Unread);
    let Ownership::Owned { order, buyer } = owned(&e) else { unreachable!() };
    let old = WorkOrder { read_at: NOW - BOND_MAX_AGE - 1, ..order };
    assert_eq!(v(Some(&l), Ownership::Owned { order: old, buyer }), WorkVerdict::Unread);
}

#[test]
fn only_this_machines_paid_order_for_it_counts() {
    let e = entry(SettleMode::Work);
    let l = listing(&e);
    let v = |o: Ownership| work_verdict(&e, Some(&l), o, NOW);
    assert_eq!(v(Ownership::NotOwned), WorkVerdict::NotBought);
    let Ownership::Owned { order, buyer } = owned(&e) else { unreachable!() };
    for (bad, why) in [
        (WorkOrder { state: ORDER_PAID - 1, ..order }, "contested"),
        (WorkOrder { state: ORDER_PAID + 1, ..order }, "refunded"),
        (WorkOrder { listing_id: [0x22; 32], ..order }, "another listing"),
        (WorkOrder { buyer: [0x99; 20], ..order }, "another buyer"),
        (WorkOrder { price: PRICE - 1, ..order }, "another price"),
    ] {
        assert_eq!(v(Ownership::Owned { order: bad, buyer }), WorkVerdict::NotBought, "{why}");
    }
}
