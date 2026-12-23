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
//! The calls of a deposit checked against what the wallet itself expects:
//! the target, the wei, the spender and amount of the approval, and the
//! asset and units of the payment. Anything else is refused.

use crate::shield::pool_check::{
    approve_ok, claim_ok, claim_ok_head, deposit_ok, pay_ok, APPROVE, CLAIM, NOT_THE_DEPOSIT, PAY,
};
use crate::shield::pool_plan::CallHead;

const POOL: [u8; 20] = [0x26; 20];
const TOKEN: [u8; 20] = [0xa0; 20];
const ETH: [u8; 20] = [0; 20];

fn head(to: [u8; 20], wei: u128, len: usize) -> CallHead {
    CallHead { to, wei, len }
}

#[test]
fn an_eth_deposit_is_one_call_to_the_pool_with_exactly_the_amount() {
    assert_eq!(deposit_ok(&[head(POOL, 5_000, 1284)], &POOL, &ETH, 5_000, 5_000), Ok(()));
    let refused = |calls: &[CallHead], cost| {
        assert_eq!(deposit_ok(calls, &POOL, &ETH, 5_000, cost), Err(NOT_THE_DEPOSIT))
    };
    refused(&[head(POOL, 5_015, 1284)], 5_000);
    refused(&[head(POOL, 5_000, 1284)], 5_015);
    refused(&[head(TOKEN, 5_000, 1284)], 5_000);
    refused(&[head(TOKEN, 0, 68), head(POOL, 5_000, 1284)], 5_000);
    refused(&[], 5_000);
}

#[test]
fn a_token_deposit_approves_on_the_token_and_pays_the_pool_with_no_wei() {
    let good = [head(TOKEN, 0, 68), head(POOL, 0, 1284)];
    assert_eq!(deposit_ok(&good, &POOL, &TOKEN, 25_000, 25_000), Ok(()));
    let refused = |calls: &[CallHead]| {
        assert_eq!(deposit_ok(calls, &POOL, &TOKEN, 25_000, 25_000), Err(NOT_THE_DEPOSIT))
    };
    refused(&[head(POOL, 0, 68), head(POOL, 0, 1284)]);
    refused(&[head(TOKEN, 1, 68), head(POOL, 0, 1284)]);
    refused(&[head(TOKEN, 0, 100), head(POOL, 0, 1284)]);
    refused(&[head(TOKEN, 0, 68), head(TOKEN, 0, 1284)]);
    refused(&[head(TOKEN, 0, 68), head(POOL, 1, 1284)]);
    refused(&[head(POOL, 0, 1284)]);
}

#[test]
fn the_approval_names_the_pool_and_exactly_the_amount() {
    let mut data = APPROVE.to_vec();
    data.extend([0u8; 12]);
    data.extend(POOL);
    data.extend([0u8; 16]);
    data.extend(25_000u128.to_be_bytes());
    assert!(approve_ok(&data, &POOL, 25_000));
    assert!(!approve_ok(&data, &POOL, 25_001));
    assert!(!approve_ok(&data, &TOKEN, 25_000));
    let mut unlimited = data.clone();
    unlimited[36..].fill(0xff);
    assert!(!approve_ok(&unlimited, &POOL, 25_000));
    assert!(!approve_ok(&data[..67], &POOL, 25_000));
}

#[test]
fn the_payment_names_the_asset_and_the_units() {
    let mut data = PAY.to_vec();
    data.extend([0u8; 12]);
    data.extend(TOKEN);
    data.extend([0u8; 24]);
    data.extend(25_000u64.to_be_bytes());
    data.extend([7u8; 200]);
    assert!(pay_ok(&data, &TOKEN, 25_000));
    assert!(!pay_ok(&data, &ETH, 25_000));
    assert!(!pay_ok(&data, &TOKEN, 25_001));
    assert!(!pay_ok(&data[..60], &TOKEN, 25_000));
    let mut other = data.clone();
    other[0] ^= 1;
    assert!(!pay_ok(&other, &TOKEN, 25_000));
}

#[test]
fn a_claim_names_its_receiver_and_asset_and_nothing_else() {
    let to = [0x3c; 20];
    let mut data = CLAIM.to_vec();
    for word in [&to, &TOKEN] {
        data.extend([0u8; 12]);
        data.extend(word);
    }
    assert!(claim_ok(&data, &to, &TOKEN));
    assert!(!claim_ok(&data, &TOKEN, &to) && !claim_ok(&data, &to, &ETH));
    for i in 0..data.len() {
        let mut other = data.clone();
        other[i] ^= 1;
        assert!(!claim_ok(&other, &to, &TOKEN), "byte {i}");
    }
    assert!(
        !claim_ok(&data[..67], &to, &TOKEN) && !claim_ok(&[&data[..], &[0]].concat(), &to, &TOKEN)
    );

    assert!(claim_ok_head(&[head(POOL, 0, 68)], &POOL));
    let two = [head(POOL, 0, 68), head(POOL, 0, 68)];
    for bad in [&[][..], &two, &[head(TOKEN, 0, 68)], &[head(POOL, 1, 68)], &[head(POOL, 0, 67)]] {
        assert!(!claim_ok_head(bad, &POOL));
    }
}
