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
//! A commerce block as a publisher writes it: a work sale keeps the listing
//! id it names and must name one; the bond of every other mode is that of the payee.

use nonos_marketplace_abi::{bond_id, SettleMode};

use super::encode_commerce::to_commerce;
use super::schema::CommerceJson;
use super::units::{settle_mode, settle_mode_str};
use crate::hosts::Host;

const PUBLISHER: [u8; 32] = [0x11; 32];
const PAYEE: &str = "0x00000000000000000000000000000000000000aa";

fn json(mode: &str, bond: &str) -> CommerceJson {
    CommerceJson {
        payee: PAYEE.into(),
        bond_id: bond.into(),
        unit: "install".into(),
        unit_price: "5".into(),
        min_charge: String::new(),
        settle_mode: mode.into(),
        proof_reqs: Vec::new(),
        binding_sig: String::new(),
    }
}

#[test]
fn a_work_sale_keeps_the_listing_it_names_and_must_name_one() {
    let listing = format!("0x{}", "ab".repeat(32));
    let c = to_commerce(&json("work", &listing), &PUBLISHER).expect("a named listing");
    assert_eq!((c.settle_mode, c.bond_id), (SettleMode::Work, [0xab; 32]));
    assert!(to_commerce(&json("work", ""), &PUBLISHER).is_err(), "no listing named");
}

#[test]
fn every_other_mode_takes_the_payees_bond_alone() {
    let c = to_commerce(&json("voucher", ""), &PUBLISHER).expect("derived");
    assert_eq!(c.bond_id, bond_id(&Host, &c.payee, &PUBLISHER));
    let other = format!("0x{}", "ab".repeat(32));
    assert!(to_commerce(&json("escrow", &other), &PUBLISHER).is_err(), "another bond");
}

#[test]
fn each_mode_reads_back_as_its_word() {
    for word in ["free", "voucher", "escrow", "work"] {
        assert_eq!(settle_mode_str(settle_mode(word).expect("known")), word);
    }
    assert!(settle_mode("subscription").is_err());
}
