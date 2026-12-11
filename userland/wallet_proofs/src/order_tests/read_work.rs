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
//! A work sale is read as a purchase only until this machine has bought
//! it: the bond byte may fail as NotBought, and as nothing else.

use nonos_market_proto::BondCode;
use nonos_marketplace_abi::SettleMode;

use super::fixture::buy;
use super::read_fixture::{commerce, escrow, ready, CHAIN};
use crate::order::read::{read_named, Named};
use crate::order::work::WorkBuy;

fn sale() -> WorkBuy {
    let b = buy();
    WorkBuy { chain_id: CHAIN, payee: b.payee, listing_id: b.bond_id, price: b.amount }
}

#[test]
fn a_work_sale_not_yet_bought_is_bought_by_its_listing_and_price() {
    let c = commerce(SettleMode::Work);
    let got = read_named(CHAIN, &c, &escrow(), &ready(&[10], BondCode::NotBought));
    assert_eq!(got, Ok(Named::Work(sale())));
    let s = sale().start();
    assert_eq!((s.chain_id, s.listing_id, s.price), (CHAIN, buy().bond_id, buy().amount));
}

#[test]
fn a_work_sale_bought_already_is_installed_not_bought_again() {
    let c = commerce(SettleMode::Work);
    for bond in [BondCode::Active, BondCode::NotNeeded] {
        let said = read_named(CHAIN, &c, &escrow(), &ready(&[], bond));
        assert!(matches!(said, Err(s) if s.contains("bought it already")), "{bond:?}");
    }
}

#[test]
fn not_bought_excuses_only_a_work_sale_and_no_other_failure() {
    let work = commerce(SettleMode::Work);
    for bond in [BondCode::Unread, BondCode::WorkDiffers] {
        assert!(read_named(CHAIN, &work, &escrow(), &ready(&[], bond)).is_err(), "{bond:?}");
    }
    let gate = ready(&[2, 10], BondCode::NotBought);
    assert!(read_named(CHAIN, &work, &escrow(), &gate).is_err(), "another failing gate");
    let differs = ready(&[10], BondCode::WorkDiffers);
    assert!(read_named(CHAIN, &work, &escrow(), &differs).is_err(), "the bond gate, not bought");
    for mode in [SettleMode::Escrow, SettleMode::Voucher] {
        let c = commerce(mode);
        let r = ready(&[10], BondCode::NotBought);
        assert!(read_named(CHAIN, &c, &escrow(), &r).is_err(), "{mode:?}");
    }
}
