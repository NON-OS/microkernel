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

//! The Vyper 0.4.3 storage rule, as an EVM ran it: a contract with a
//! HashMap[bytes32, Order] at slot 10 stored Order(2, 111, 222, 333, 0xaa)
//! under the key 0x00 01 .. 1f, and the five words were read back at the
//! slot below and the four after it. With the key first instead, all five
//! read zero. NoxListingRegistry, publishing release 0x03.. under listing
//! 0x8abf..1b, stored its four Release words from the nested slot below.

use nonos_eth_proof::{address_key, nested_slot, slot_after, vyper_slot};

const KEY: [u8; 32] = {
    let mut k = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        k[i] = i as u8;
        i += 1;
    }
    k
};

fn hex32(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

#[test]
fn a_hashmap_value_sits_at_keccak_of_slot_then_key() {
    let seen = hex32("b00593250686c4b5ed0f21262b561d30e274e9c0e377ab564fff9f0b506390fe");
    assert_eq!(vyper_slot(10, &KEY), seen);
}

#[test]
fn struct_members_follow_one_slot_each() {
    let base = vyper_slot(10, &KEY);
    // The base ends 0x90fe, so member 4 carries into the byte before.
    let want = hex32("b00593250686c4b5ed0f21262b561d30e274e9c0e377ab564fff9f0b50639102");
    assert_eq!(slot_after(&base, 4), want);
    assert_eq!(slot_after(&base, 0), base);
}

#[test]
fn slot_numbers_carry_and_wrap_like_the_evm() {
    let mut low = [0u8; 32];
    low[31] = 0xff;
    let mut want = [0u8; 32];
    want[30] = 1;
    want[31] = 3;
    assert_eq!(slot_after(&low, 4), want);
    assert_eq!(slot_after(&[0xff; 32], 1), [0; 32]);
}

#[test]
fn an_address_key_is_left_padded() {
    let k = address_key(&[0xab; 20]);
    assert_eq!(k[..12], [0; 12]);
    assert_eq!(k[12..], [0xab; 20]);
}

#[test]
fn a_nested_hashmap_value_sits_at_keccak_of_its_outer_slot_then_key() {
    let listing = hex32("8abf3948834daf1de1441e648e5aee1deaff2f1496a74491cd302ebcccc94a1b");
    let seen = hex32("8c1cfc942eb317f2e43165fbecb45b7c9548ff2ffed9f0ef27e69606d0e71375");
    assert_eq!(nested_slot(&vyper_slot(0, &listing), &[3; 32]), seen);
}
