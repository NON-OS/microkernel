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
//! A settle call checked against the spend asked for: the selector, the
//! payee, the asset, nothing paid in, and exactly the asked amount paid
//! out to the asked receiver, or nothing paid out at all.

use crate::shield::pool_plan::CallHead;
use crate::shield::pool_spend_check::{settle_only, spend_ok, Asked, RECORD, SETTLE};

const OWN: [u8; 20] = [0x5e; 20];
const TOKEN: [u8; 20] = [0xa0; 20];
const RECEIVER: [u8; 20] = [0xde; 20];

/* A settle call as the pool core writes it: head, record, proof, indices. */
fn call(
    asset: [u8; 20],
    amount_in: u64,
    amount_out: u64,
    who: [u8; 20],
    payee: [u8; 20],
) -> Vec<u8> {
    let mut record = vec![7u8; RECORD];
    record[200..216].fill(0);
    record[216..236].copy_from_slice(&asset);
    record[236..244].copy_from_slice(&amount_in.to_be_bytes());
    record[244..252].copy_from_slice(&amount_out.to_be_bytes());
    record[252..272].copy_from_slice(&who);
    let word = |n: u64| [[0u8; 24].as_slice(), &n.to_be_bytes()].concat();
    let mut data = SETTLE.to_vec();
    data.extend(word(0x80));
    data.extend(word(0x80 + 32 + 1536));
    data.extend([0u8; 12]);
    data.extend(payee);
    data.extend(word(0x4000));
    data.extend(word(RECORD as u64));
    data.extend(record);
    data.extend([0u8; 30]);
    data.extend([9u8; 600]);
    data
}

fn asked(out: u64) -> Asked {
    Asked { asset: TOKEN, out, receiver: RECEIVER, own: OWN }
}

#[test]
fn a_private_payment_pays_nothing_out_and_names_this_account_as_payee() {
    assert!(spend_ok(&call(TOKEN, 0, 0, [0; 20], OWN), &asked(0)));
    assert!(!spend_ok(&call(TOKEN, 0, 1, RECEIVER, OWN), &asked(0)));
    assert!(!spend_ok(&call(TOKEN, 1, 0, [0; 20], OWN), &asked(0)));
    assert!(!spend_ok(&call([0; 20], 0, 0, [0; 20], OWN), &asked(0)));
    assert!(!spend_ok(&call(TOKEN, 0, 0, [0; 20], RECEIVER), &asked(0)));
}

#[test]
fn a_withdrawal_pays_exactly_the_units_to_the_receiver_asked() {
    assert!(spend_ok(&call(TOKEN, 0, 500, RECEIVER, OWN), &asked(500)));
    assert!(!spend_ok(&call(TOKEN, 0, 501, RECEIVER, OWN), &asked(500)));
    assert!(!spend_ok(&call(TOKEN, 0, 500, OWN, OWN), &asked(500)));
    assert!(!spend_ok(&call(TOKEN, 0, 0, RECEIVER, OWN), &asked(500)));
}

#[test]
fn a_relay_or_a_tip_is_refused() {
    let good = call(TOKEN, 0, 500, RECEIVER, OWN);
    let at = SETTLE.len() + 5 * 32;
    for byte in [200, 207, 208, 215] {
        let mut paid = good.clone();
        paid[at + byte] = 1;
        assert!(!spend_ok(&paid, &asked(500)), "{byte}");
    }
}

#[test]
fn another_selector_a_moved_record_or_a_cut_call_is_refused() {
    let good = call(TOKEN, 0, 500, RECEIVER, OWN);
    let mut other = good.clone();
    other[3] ^= 1;
    assert!(!spend_ok(&other, &asked(500)));
    let mut moved = good.clone();
    moved[35] = 0xa0;
    assert!(!spend_ok(&moved, &asked(500)));
    let mut long = good.clone();
    long[4 + 4 * 32 + 31] ^= 1;
    assert!(!spend_ok(&long, &asked(500)));
    assert!(!spend_ok(&good[..1000], &asked(500)));
    assert!(!spend_ok(&[], &asked(500)));
}

#[test]
fn a_spend_is_one_call_to_the_pool_without_wei() {
    let pool = [0x26; 20];
    let call = |to, wei| CallHead { to, wei, len: 56_000 };
    assert!(settle_only(&[call(pool, 0)], &pool).is_ok());
    assert!(settle_only(&[call(pool, 1)], &pool).is_err());
    assert!(settle_only(&[call(TOKEN, 0)], &pool).is_err());
    assert!(settle_only(&[call(pool, 0), call(pool, 0)], &pool).is_err());
    assert!(settle_only(&[], &pool).is_err());
}
