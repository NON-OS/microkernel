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

//! Settle proves a purchase from the Settlement order the receipt names.
//! The order slots are the ones an EVM wrote an order to (order id 0x0a
//! repeated), and any member that differs from the event is refused: a
//! receipt one host serves cannot stand in for an order the chain holds.

extern crate alloc;

#[path = "../../capsule_nox_settle/src/chain/paid_order.rs"]
pub mod paid_order;
#[path = "../../capsule_nox_settle/src/chain/words.rs"]
pub mod words;

use nonos_settle_proto::{Purchased, EAGAIN, EIO, EPROTO};
use paid_order::{order_slots, paid_order};

/// The base the EVM stored order 0x0a.. at, from a Vyper 0.4.3 contract
/// with the Settlement orders map at slot 11.
const BASE: &str = "8ab2e7d982ddadc39ab1ab40f45a4c52ae76902d61020795da11c8eb9bef5c94";

fn word(v: u128) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[16..].copy_from_slice(&v.to_be_bytes());
    w
}

fn hex(s: &str) -> [u8; 32] {
    let mut w = [0u8; 32];
    for (i, b) in w.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    w
}

fn bought() -> Purchased {
    Purchased {
        order_id: [0x0a; 32],
        listing_id: [0xbb; 32],
        buyer: [0xcc; 20],
        price: 555,
        escrowed: false,
    }
}

/// The stored order for `bought`, paid at once: no hold, state PAID.
fn stored() -> [[u8; 32]; 5] {
    let mut buyer = [0u8; 32];
    buyer[12..].copy_from_slice(&[0xcc; 20]);
    [[0xbb; 32], buyer, word(0), word(3), word(555)]
}

#[test]
fn the_slots_are_the_members_an_evm_wrote() {
    let base = hex(BASE);
    let slots = order_slots(&[0x0a; 32]);
    assert_eq!(slots.len(), 5);
    for (n, slot) in slots.iter().enumerate() {
        let mut want = base;
        want[31] += n as u8;
        assert_eq!(*slot, want, "member {n}");
    }
}

#[test]
fn a_stored_order_like_the_event_proves_it() {
    assert_eq!(paid_order(&stored(), &bought()), Ok(()));
    let mut held = stored();
    held[2] = word(1_800_000_000);
    held[3] = word(1);
    assert_eq!(paid_order(&held, &Purchased { escrowed: true, ..bought() }), Ok(()));
}

#[test]
fn no_order_at_the_head_waits() {
    let mut none = stored();
    none[3] = word(0);
    assert_eq!(paid_order(&none, &bought()), Err(EAGAIN));
}

#[test]
fn a_member_unlike_the_event_is_refused() {
    let cases: [(usize, [u8; 32]); 5] =
        [(0, [0xbd; 32]), (1, word(0xcc)), (2, word(1)), (3, word(5)), (4, word(554))];
    for (member, value) in cases {
        let mut words = stored();
        words[member] = value;
        assert_eq!(paid_order(&words, &bought()), Err(EIO), "member {member}");
    }
}

#[test]
fn an_escrowed_event_needs_a_held_order() {
    assert_eq!(paid_order(&stored(), &Purchased { escrowed: true, ..bought() }), Err(EIO));
}

#[test]
fn a_word_no_order_could_hold_is_refused() {
    let mut wide = stored();
    wide[3][0] = 1;
    assert_eq!(paid_order(&wide, &bought()), Err(EPROTO));
    assert_eq!(paid_order(&stored()[..4], &bought()), Err(EPROTO));
}
