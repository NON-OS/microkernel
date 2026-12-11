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

//! The meter and NoxWorkSettlement must hash a voucher and derive a channel
//! id identically. Both sides pin the same two values for the same inputs:
//! this file, and nox/package/contracts/test/unit/MeterParity.t.sol, which
//! computes them with the code of the contract.

mod host;

use host::{keccak, Host};
use nonos_nox_config::VOUCHER;
use nonos_nox_meter::voucher::{ChannelKey, Voucher};

fn hex32(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

#[test]
fn the_voucher_typehash_is_the_contracts() {
    let want = hex32("6481006cfbd6bb98804dafc05500eb2c23dbdb5206a1d046cdb9b2621c2780fe");
    assert_eq!(keccak(VOUCHER.type_string.as_bytes()), want);
}

#[test]
fn the_voucher_struct_hash_is_the_contracts() {
    let v = Voucher {
        channel_id: [1; 32],
        payer: [0xaa; 20],
        payee: [0xbb; 20],
        listing_id: [2; 32],
        unit: [3; 32],
        cumulative: 0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10,
        seq: 7,
        expiry: 1_900_000_000,
        usage_root: [4; 32],
    };
    let want = hex32("8acd5a0d3d91d0a4cef53f561d01c46cf8101d801355f25d7d2ecde7609c96b9");
    assert_eq!(v.struct_hash(&Host), want);
}

#[test]
fn the_channel_id_is_the_contracts() {
    let key = ChannelKey {
        chain_id: 1,
        settlement: [0xcc; 20],
        payer: [0xaa; 20],
        payee: [0xbb; 20],
        listing_id: [2; 32],
        open_nonce: 5,
    };
    let want = hex32("61c4f656314d713a9db8e0c5c44edc4bfc08d10b8d69fb265d34c9b21d0dfdb8");
    assert_eq!(key.id(&Host), want);
}
