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
//! listingOf and the words of orderOf, as settle answers them, for the work
//! the tests of cache.

use alloc::vec::Vec;

pub const CHAIN: u64 = 31_337;
pub const NOW: u64 = 1_800_000_000;
pub const MS: u64 = NOW * 1000;
pub const PRICE: u128 = 7_000;
pub const METER: [u8; 20] = [0x3C; 20];
pub const ORDER: [u8; 32] = [0x0d; 32];

pub fn word(v: u128) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[16..].copy_from_slice(&v.to_be_bytes());
    w
}

pub fn address(a: [u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(&a);
    w
}

/// listingOf for a listing sold once at `price` paying `payout`.
pub fn listing_words(unit: [u8; 32], price: u128, payout: [u8; 20]) -> Vec<[u8; 32]> {
    let listing = [word(1), word(1), unit, word(price), address(payout)];
    let rest = [[0x88; 32], [0; 32], word(500), [0x66; 32], word(1), word(1), word(0)];
    [[[0x44; 32]].as_slice(), &listing, &rest].concat()
}

/// orderOf for a paid order of `listing` by `buyer`.
pub fn order_words(listing: [u8; 32], buyer: [u8; 20], state: u128) -> Vec<[u8; 32]> {
    Vec::from([listing, address(buyer), word(0), word(state), word(PRICE)])
}
