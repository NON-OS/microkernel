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

//! A purchase proven from the Settlement storage at the verified head: the
//! order the receipt names must be stored there with the same listing,
//! buyer, price and escrow. One host serves the receipt that says which order
//! a transaction placed; the order itself is proven, so the most a lying
//! host can name is another real order of the same buyer, listing and
//! price.

use alloc::vec::Vec;

use nonos_eth_proof::{slot_after, vyper_slot};
use nonos_nox_config::SETTLE_ORDER_STATE_MAX;
use nonos_nox_config::{SETTLE_ORDERS_SLOT, SETTLE_ORDER_BUYER, SETTLE_ORDER_HELD_UNTIL};
use nonos_nox_config::{SETTLE_ORDER_LISTING, SETTLE_ORDER_PRICE, SETTLE_ORDER_STATE};
use nonos_settle_proto::{Purchased, EAGAIN, EIO, EPROTO};

use super::words::{addr_word, word_u128};

const MEMBERS: [u8; 5] = [
    SETTLE_ORDER_LISTING,
    SETTLE_ORDER_BUYER,
    SETTLE_ORDER_HELD_UNTIL,
    SETTLE_ORDER_STATE,
    SETTLE_ORDER_PRICE,
];

pub fn order_slots(order: &[u8; 32]) -> Vec<[u8; 32]> {
    let base = vyper_slot(SETTLE_ORDERS_SLOT, order);
    MEMBERS.iter().map(|&m| slot_after(&base, m)).collect()
}

/// Ok when the stored order is the one `ev` claims. EAGAIN while there is
/// no order yet: the head can trail the block that placed it.
pub fn paid_order(words: &[[u8; 32]], ev: &Purchased) -> Result<(), i32> {
    let [listing, buyer, held_until, state, price] = words else { return Err(EPROTO) };
    let state = word_u128(state).ok_or(EPROTO)?;
    if state == 0 {
        return Err(EAGAIN);
    }
    let held = word_u128(held_until).ok_or(EPROTO)? != 0;
    let same = state <= u128::from(SETTLE_ORDER_STATE_MAX)
        && *listing == ev.listing_id
        && *buyer == addr_word(&ev.buyer)
        && word_u128(price) == Some(ev.price)
        && held == ev.escrowed;
    match same {
        true => Ok(()),
        false => Err(EIO),
    }
}
