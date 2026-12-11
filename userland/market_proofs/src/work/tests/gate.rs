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
//! The bond byte of a Work sale from the work cache: unread until the listing,
//! the meter answer and the order are all read; then the verdict.

use alloc::vec::Vec;

use nonos_market_proto::BondCode;
use nonos_marketplace_abi::{MarketplaceEntry, SettleMode};
use nonos_nox_config::UNIT_INSTALL;
use nonos_payment_proto::OwnedReply;

use super::words::{listing_words, order_words, CHAIN, METER, MS, NOW, ORDER, PRICE};
use crate::abi_v3::fixtures::sold;
use crate::bonds::Ask;
use crate::work::{work_gate, WorkCache, NOT_OWNED_RECHECK, VIEW_LISTING, VIEW_ORDER};

const LISTING: [u8; 32] = [0x11; 32];

fn entry() -> MarketplaceEntry {
    let mut e = sold().entries[0].clone();
    let c = e.commerce.as_mut().unwrap();
    (c.settle_mode, c.unit_price, c.unit, c.bond_id) =
        (SettleMode::Work, PRICE, UNIT_INSTALL, LISTING);
    e
}

fn payee() -> [u8; 20] {
    entry().commerce.unwrap().payee
}

fn ask(view: u16, id: [u8; 32]) -> Option<Ask> {
    Some(Ask { chain: CHAIN, view, args: Vec::from([id]) })
}

/// A cache that has read the listing and asked the meter, which `owned`.
fn read(owned: Option<OwnedReply>) -> WorkCache {
    let mut c = WorkCache::default();
    assert_eq!(work_gate(&mut c, &entry(), Some(CHAIN), NOW), Some(BondCode::Unread));
    assert_eq!(c.next(MS), ask(VIEW_LISTING, LISTING));
    assert_eq!(c.on_answer(Some(listing_words(UNIT_INSTALL, PRICE, payee())), MS), None);
    assert_eq!(c.next_owned(), Some((CHAIN, LISTING)));
    c.put_owned((CHAIN, LISTING), owned, NOW);
    c
}

#[test]
fn a_bought_sale_passes_once_its_order_is_read_paid() {
    let mut c = read(Some(OwnedReply { order_id: ORDER, meter: METER }));
    assert_eq!(c.next(MS), ask(VIEW_ORDER, ORDER), "the order the meter named");
    assert_eq!(work_gate(&mut c, &entry(), Some(CHAIN), NOW), Some(BondCode::Unread));
    assert_eq!(c.on_answer(Some(order_words(LISTING, METER, 3)), MS), None);
    assert_eq!(work_gate(&mut c, &entry(), Some(CHAIN), NOW + 1), Some(BondCode::Active));
}

#[test]
fn a_refunded_order_or_anothers_is_not_bought() {
    for (words, why) in [
        (order_words(LISTING, METER, 4), "refunded"),
        (order_words(LISTING, [0x99; 20], 3), "another buyer"),
        (order_words([0x22; 32], METER, 3), "another listing"),
    ] {
        let mut c = read(Some(OwnedReply { order_id: ORDER, meter: METER }));
        c.next(MS);
        c.on_answer(Some(words), MS);
        let code = work_gate(&mut c, &entry(), Some(CHAIN), NOW);
        assert_eq!(code, Some(BondCode::NotBought), "{why}");
    }
}

#[test]
fn not_owned_is_not_bought_and_the_meter_is_asked_again_soon() {
    let mut c = read(None);
    assert_eq!(work_gate(&mut c, &entry(), Some(CHAIN), NOW), Some(BondCode::NotBought));
    assert_eq!(c.next_owned(), None, "not again at once");
    work_gate(&mut c, &entry(), Some(CHAIN), NOW + NOT_OWNED_RECHECK);
    assert_eq!(c.next_owned(), Some((CHAIN, LISTING)), "again after the recheck");
}

#[test]
fn a_listing_unlike_the_block_differs_and_other_modes_are_not_this_gate() {
    let mut c = WorkCache::default();
    work_gate(&mut c, &entry(), Some(CHAIN), NOW);
    c.next(MS);
    c.on_answer(Some(listing_words(UNIT_INSTALL, PRICE + 1, payee())), MS);
    c.put_owned((CHAIN, LISTING), None, NOW);
    assert_eq!(work_gate(&mut c, &entry(), Some(CHAIN), NOW), Some(BondCode::WorkDiffers));
    assert_eq!(work_gate(&mut c, &entry(), None, NOW), Some(BondCode::Unread), "no chain");
    let mut voucher = entry();
    voucher.commerce.as_mut().unwrap().settle_mode = SettleMode::Voucher;
    assert_eq!(work_gate(&mut WorkCache::default(), &voucher, Some(CHAIN), NOW), None);
}

#[test]
fn a_failed_or_late_read_keeps_nothing_and_frees_the_slot() {
    let mut c = WorkCache::default();
    work_gate(&mut c, &entry(), Some(CHAIN), NOW);
    c.next(MS);
    assert_eq!(c.on_answer(None, MS), None);
    assert!(!c.waiting());
    work_gate(&mut c, &entry(), Some(CHAIN), NOW);
    c.next(MS);
    assert_eq!(c.tick(MS + crate::bonds::STEP_MS - 1), None);
    assert!(c.waiting());
    c.tick(MS + crate::bonds::STEP_MS);
    assert!(!c.waiting());
    c.next(MS);
    assert_eq!(
        c.on_answer(Some(listing_words(UNIT_INSTALL, PRICE, payee())[..12].to_vec()), MS),
        None
    );
    assert_eq!(work_gate(&mut c, &entry(), Some(CHAIN), NOW), Some(BondCode::Unread), "12 words");
}
