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
//! listingOf and the words of orderOf, read strictly.

use nonos_marketplace_abi::{WorkListing, WorkOrder};

fn word(v: u128) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[16..].copy_from_slice(&v.to_be_bytes());
    w
}

fn address(a: [u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(&a);
    w
}

fn entry_words() -> Vec<[u8; 32]> {
    let (unit, salt) = ([0x55; 32], [0x66; 32]);
    let listing = [word(1), word(1), unit, word(7_000), address([0x77; 20])];
    let rest = [[0x88; 32], [0; 32], word(500), salt, word(1), word(1), word(0)];
    [[[0x44; 32]].as_slice(), &listing, &rest].concat()
}

#[test]
fn a_listing_reads_from_its_thirteen_words() {
    let l = WorkListing::from_words(&entry_words(), 9).unwrap();
    assert_eq!((l.price_model, l.unit, l.price), (1, [0x55; 32], 7_000));
    assert_eq!((l.payout, l.active, l.read_at), ([0x77; 20], true, 9));
}

#[test]
fn a_listing_with_any_word_out_of_its_type_is_no_reading() {
    let good = entry_words();
    assert!(WorkListing::from_words(&good[..12], 0).is_none());
    let mut high = [0u8; 32];
    high[0] = 1;
    // kind, priceModel, price, payout, active, stakeLocked, open.
    for i in [1, 2, 4, 5, 10, 11, 12] {
        let mut w = good.clone();
        w[i] = high;
        assert!(WorkListing::from_words(&w, 0).is_none(), "word {i}");
    }
    let mut two = good;
    two[10] = word(2);
    assert!(WorkListing::from_words(&two, 0).is_none(), "active 2");
}

#[test]
fn an_order_reads_from_its_five_words() {
    let w = [[0x11; 32], address([0x3C; 20]), word(0), word(3), word(7_000)];
    let o = WorkOrder::from_words(&w, 4).unwrap();
    assert_eq!((o.listing_id, o.buyer, o.state, o.price), ([0x11; 32], [0x3C; 20], 3, 7_000));
    let mut high = [0u8; 32];
    high[0] = 1;
    for i in 1..5 {
        let mut bad = w;
        bad[i] = high;
        assert!(WorkOrder::from_words(&bad, 0).is_none(), "word {i}");
    }
    assert!(WorkOrder::from_words(&w[..4], 0).is_none());
}
