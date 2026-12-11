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

//! A work listing from the entry: its price model from the commerce block,
//! paid to this account only, and a Statement that signs exactly this
//! listing under the newest attestation of this machine.

use nonos_marketplace_abi::{Keccak, MarketplaceEntry, PriceKind, SettleMode};
use nonos_nox_config::STATEMENT_LISTING;
use nonos_nox_work::Listing;

use super::fixture::{entry, K, ME};
use crate::intent::{list_of, Behind, Why};
use crate::publisher::Refused;

const SETTLEMENT: [u8; 20] = [0xe7; 20];

fn behind() -> Behind {
    Behind {
        machine_id: [0x44; 32],
        release: [0x55; 32],
        attestation: 2,
        content_hash: [0x11; 32],
        claim_hash: [0; 32],
        stake: 100,
        salt: [0x33; 32],
    }
}

/// The id the List call gives a listing with this machine, content and
/// salt: what the commerce block of a Work entry must name.
fn work_id() -> [u8; 32] {
    let b = behind();
    let (kind, price_model, unit, price, payout) = (1, 1, [0; 32], 0, ME);
    let (content_hash, claim_hash, stake, salt) = (b.content_hash, b.claim_hash, 0, b.salt);
    let l =
        Listing { kind, price_model, unit, price, payout, content_hash, claim_hash, stake, salt };
    l.id(&K, 31_337, &SETTLEMENT, &b.machine_id)
}

/// A Work entry naming the listing of this call.
fn work() -> MarketplaceEntry {
    let mut e = entry(SettleMode::Work);
    e.commerce.as_mut().unwrap().bond_id = work_id();
    e
}

#[test]
fn each_commerce_mode_is_its_price_model() {
    let model = |mode, kind| {
        let mut e = if mode == SettleMode::Work { work() } else { entry(mode) };
        e.price.kind = kind;
        list_of(&K, &e, &ME, 1, &behind(), 31_337, &SETTLEMENT).map(|(l, _)| l.price_model)
    };
    assert_eq!(model(SettleMode::Work, PriceKind::OneTime), Ok(1), "paid once");
    assert_eq!(model(SettleMode::Voucher, PriceKind::UsageMetered), Ok(2), "per use");
    assert_eq!(model(SettleMode::Escrow, PriceKind::OneTime), Ok(3), "escrowed");
    assert_eq!(model(SettleMode::Free, PriceKind::Subscription), Err(Why::Unpriced));
    // Free commerce with a price shown is not a sale: the market refuses it.
    assert_eq!(model(SettleMode::Free, PriceKind::OneTime), Err(Why::Unpriced));
    assert_eq!(model(SettleMode::Work, PriceKind::Free), Err(Why::Unpriced));
    let mut free = entry(SettleMode::Free);
    free.price.kind = PriceKind::Free;
    let (l, _) = list_of(&K, &free, &ME, 1, &behind(), 31_337, &SETTLEMENT).unwrap();
    assert_eq!((l.price_model, l.price), (0, 0));
}

#[test]
fn the_statement_signs_this_listing_under_this_machine() {
    let e = work();
    let (l, s) = list_of(&K, &e, &ME, 1, &behind(), 31_337, &SETTLEMENT).unwrap();
    assert_eq!((l.payout, l.price, l.stake), (ME, 1_000, 100));
    assert_eq!(s.kind, STATEMENT_LISTING);
    assert_eq!(s.subject, l.id(&K, 31_337, &SETTLEMENT, &[0x44; 32]));
    assert_eq!(s.body, K.keccak256(&l.words().concat()));
    assert_eq!((s.machine_id, s.release, s.attestation, s.seq), ([0x44; 32], [0x55; 32], 2, 0));
}

#[test]
fn only_the_payee_lists_and_only_with_a_stake() {
    let e = work();
    let other = [0x99; 20];
    let refused = list_of(&K, &e, &other, 1, &behind(), 31_337, &SETTLEMENT);
    assert_eq!(refused.map(|_| ()), Err(Why::Entry(Refused::NotPayee)));
    let mut unsold = entry(SettleMode::Free);
    unsold.commerce = None;
    let refused = list_of(&K, &unsold, &ME, 1, &behind(), 31_337, &SETTLEMENT);
    assert_eq!(refused.map(|_| ()), Err(Why::Entry(Refused::NotSold)));
    let nothing = Behind { stake: 0, ..behind() };
    assert_eq!(
        list_of(&K, &e, &ME, 1, &nothing, 31_337, &SETTLEMENT).map(|_| ()),
        Err(Why::Unpriced)
    );
    assert_eq!(
        list_of(&K, &e, &ME, 5, &behind(), 31_337, &SETTLEMENT).map(|_| ()),
        Err(Why::Unpriced)
    );
}

#[test]
fn a_work_sale_lists_only_the_listing_its_commerce_block_names() {
    let (l, s) = list_of(&K, &work(), &ME, 1, &behind(), 31_337, &SETTLEMENT).unwrap();
    assert_eq!(s.subject, work_id(), "the id does not depend on price or stake");
    assert_eq!(l.id(&K, 31_337, &SETTLEMENT, &behind().machine_id), work_id());
    let other = |b: Behind| list_of(&K, &work(), &ME, 1, &b, 31_337, &SETTLEMENT).map(|_| ());
    let named = Err(Why::NotItsListing);
    assert_eq!(other(Behind { machine_id: [0x45; 32], ..behind() }), named, "another machine");
    assert_eq!(other(Behind { content_hash: [0x12; 32], ..behind() }), named, "other content");
    assert_eq!(other(Behind { salt: [0x34; 32], ..behind() }), named, "another salt");
    let elsewhere = list_of(&K, &work(), &ME, 1, &behind(), 1, &SETTLEMENT).map(|_| ());
    assert_eq!(elsewhere, named, "another chain");
}
