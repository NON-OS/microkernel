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

//! A paid install proved from the receipt a chain really returned: a buy
//! on a local anvil fork of mainnet against the Solidity reference in
//! nox/package/contracts, saved verbatim as fixtures/devnet_buy.json. That
//! reference is never deployed, and the devnet scripts that produced the
//! receipt are no longer in the tree.

use crate::{verify_payment, verify_purchase, Purchase, ReceiptError};

const RECEIPT: &str = include_str!("fixtures/devnet_buy.json");
/// NoxWorkSettlement at the address of the recorded devnet run.
const SETTLEMENT: [u8; 20] = [
    0xe7, 0xf1, 0x72, 0x5e, 0x77, 0x34, 0xce, 0x28, 0x8f, 0x83, 0x67, 0xe1, 0xbb, 0x14, 0x3e, 0x90,
    0xbb, 0x3f, 0x05, 0x12,
];
const LISTING: [u8; 32] = [
    0x8b, 0xed, 0x3a, 0xaa, 0x78, 0x2b, 0x77, 0x08, 0x33, 0x3c, 0x02, 0xea, 0xe9, 0x58, 0xfe, 0xd2,
    0xf6, 0xca, 0xaf, 0xb2, 0x21, 0x8f, 0x16, 0x37, 0x85, 0x5b, 0x2b, 0xd7, 0xed, 0xaa, 0x9d, 0xf1,
];
const BUYER: [u8; 20] = [
    0x3c, 0x44, 0xcd, 0xdd, 0xb6, 0xa9, 0x00, 0xfa, 0x2b, 0x58, 0x5d, 0xd2, 0x99, 0xe0, 0x3d, 0x12,
    0xfa, 0x42, 0x93, 0xbc,
];
const PRICE: u128 = 25_000_000_000_000_000_000;

#[test]
fn the_devnet_buy_proves_a_paid_install() {
    let p: Purchase = verify_purchase(RECEIPT.as_bytes(), &SETTLEMENT, &LISTING, PRICE).unwrap();
    assert_eq!((p.buyer, p.price, p.escrowed), (BUYER, PRICE, false));
    assert_eq!(p.order_id[..4], [0x47, 0x6b, 0xe9, 0x30]);
}

#[test]
fn another_listing_settlement_or_a_higher_price_is_no_proof() {
    let none = Err(ReceiptError::NoMatchingPurchase);
    let r = RECEIPT.as_bytes();
    assert_eq!(verify_purchase(r, &SETTLEMENT, &[0x8b; 32], PRICE), none);
    assert_eq!(verify_purchase(r, &[0xe7; 20], &LISTING, PRICE), none);
    assert_eq!(verify_purchase(r, &SETTLEMENT, &LISTING, PRICE + 1), none);
}

#[test]
fn a_reverted_buy_proves_nothing() {
    let reverted = RECEIPT.replace("\"status\":\"0x1\"", "\"status\":\"0x0\"");
    assert_ne!(reverted, RECEIPT, "the fixture carries its status");
    let got = verify_purchase(reverted.as_bytes(), &SETTLEMENT, &LISTING, PRICE);
    assert_eq!(got, Err(ReceiptError::Reverted));
}

#[test]
fn the_buyers_transfer_to_the_settlement_pays_no_creator() {
    let creator = [
        0x70, 0x99, 0x79, 0x70, 0xc5, 0x18, 0x12, 0xdc, 0x3a, 0x01, 0x0c, 0x7d, 0x01, 0xb5, 0x0e,
        0x0d, 0x17, 0xdc, 0x79, 0xc8,
    ];
    let paid = verify_payment(RECEIPT.as_bytes(), &creator, 1, &super::fixtures::token());
    assert_eq!(paid, Err(ReceiptError::NoMatchingTransfer));
    let held = verify_payment(RECEIPT.as_bytes(), &SETTLEMENT, PRICE, &super::fixtures::token());
    assert_eq!(held.map(|p| (p.from, p.amount)), Ok((BUYER, PRICE)));
}
