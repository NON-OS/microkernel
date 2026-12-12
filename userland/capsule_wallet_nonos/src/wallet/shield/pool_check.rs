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
//! The calls the shield service answers for a deposit, checked before any
//! is shown or signed: the wallet works out for itself what a deposit of
//! this asset and amount must be, and refuses anything else. Pure.

use super::pool_plan::CallHead;

pub const NOT_THE_DEPOSIT: &str =
    "The shield answered calls that are not this deposit, so nothing was signed.";

/// The data of `approve(address,uint256)`: selector and two words.
const APPROVE_LEN: usize = 68;
pub const APPROVE: [u8; 4] = [0x09, 0x5e, 0xa7, 0xb3];
/// `pay(address,uint256,uint256[4],bytes)`.
pub const PAY: [u8; 4] = [0xea, 0x3f, 0xd7, 0x7a];

/// A deposit of `base` base units of `asset` into `pool`: for ETH one call
/// to the pool carrying exactly `base` wei; for a token the approval on
/// the token contract, then the payment to the pool, neither with wei.
pub fn deposit_ok(
    calls: &[CallHead],
    pool: &[u8; 20],
    asset: &[u8; 20],
    base: u128,
    cost: u128,
) -> Result<(), &'static str> {
    let eth = *asset == [0; 20];
    let ok = cost == base
        && match calls {
            [pay] if eth => pay.to == *pool && pay.wei == base,
            [approve, pay] if !eth => {
                approve.to == *asset
                    && approve.wei == 0
                    && approve.len == APPROVE_LEN
                    && pay.to == *pool
                    && pay.wei == 0
            }
            _ => false,
        };
    ok.then_some(()).ok_or(NOT_THE_DEPOSIT)
}

/// The data of the approval a token deposit sends first: the pool as the
/// spender and exactly `base` as the amount.
pub fn approve_ok(data: &[u8], pool: &[u8; 20], base: u128) -> bool {
    let mut want = [0u8; APPROVE_LEN];
    want[..4].copy_from_slice(&APPROVE);
    want[16..36].copy_from_slice(pool);
    want[52..].copy_from_slice(&base.to_be_bytes());
    data == want
}

/// The data of the payment starts with the selector of `pay` and names
/// the asset and the units in its first two words.
pub fn pay_ok(data: &[u8], asset: &[u8; 20], units: u64) -> bool {
    let word = |i: usize| data.get(4 + 32 * i..36 + 32 * i);
    let mut a = [0u8; 32];
    a[12..].copy_from_slice(asset);
    let mut u = [0u8; 32];
    u[24..].copy_from_slice(&units.to_be_bytes());
    data.starts_with(&PAY) && word(0) == Some(&a[..]) && word(1) == Some(&u[..])
}
