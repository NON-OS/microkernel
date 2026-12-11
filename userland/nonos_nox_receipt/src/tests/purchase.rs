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
//! against the Vyper NoxWorkSettlement on the local devnet (an anvil fork
//! of mainnet, chain 31337), saved verbatim as fixtures/devnet_buy.json by
//! nox/vyper/tools/devnet.py, which deploys the set as
//! nox/vyper/tools/deploy_plan.py plans it.

use crate::{verify_payment, verify_purchase, Purchase, ReceiptError};

const RECEIPT: &str = include_str!("fixtures/devnet_buy.json");
/// NoxWorkSettlement at the address of the recorded devnet run.
const SETTLEMENT: [u8; 20] = [
    0xdc, 0x64, 0xa1, 0x40, 0xaa, 0x3e, 0x98, 0x11, 0x00, 0xa9, 0xbe, 0xca, 0x4e, 0x68, 0x5f, 0x96,
    0x2f, 0x0c, 0xf6, 0xc9,
];
const LISTING: [u8; 32] = [
    0x89, 0x18, 0x26, 0x03, 0x97, 0x32, 0x67, 0xf1, 0xa5, 0x29, 0x24, 0x25, 0x60, 0x82, 0xc0, 0xfd,
    0x55, 0x0e, 0xc0, 0xec, 0xc6, 0x18, 0x2f, 0x2b, 0xc6, 0x12, 0x60, 0x72, 0x44, 0x85, 0x13, 0x19,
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
    assert_eq!(p.order_id[..4], [0x6e, 0x68, 0x5f, 0x57]);
}

#[test]
fn another_listing_settlement_or_a_higher_price_is_no_proof() {
    let none = Err(ReceiptError::NoMatchingPurchase);
    let r = RECEIPT.as_bytes();
    assert_eq!(verify_purchase(r, &SETTLEMENT, &[0x89; 32], PRICE), none);
    assert_eq!(verify_purchase(r, &[0xdc; 20], &LISTING, PRICE), none);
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
