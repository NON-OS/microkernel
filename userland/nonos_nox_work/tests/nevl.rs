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

//! The body of the wallet record, byte for byte as the NEVL v1 table of the City lays out
//! kind 0x0601: op u8, amount u128 LE, counterparty, receipt, u16 LE text.

use nonos_nox_work::nevl::{wallet_body, WalletOp, MAX_MEMO, WALLET_KIND};

#[test]
fn the_body_is_the_tables_layout() {
    let b = wallet_body(WalletOp::Escrowed, 0x0102, &[7; 32], &[9; 32], "buyEscrowed").unwrap();
    assert_eq!(WALLET_KIND, 0x0601);
    assert_eq!(b[0], 2);
    assert_eq!(&b[1..17], &[0x02, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(&b[17..49], &[7; 32]);
    assert_eq!(&b[49..81], &[9; 32]);
    assert_eq!(&b[81..83], &[11, 0]);
    assert_eq!(&b[83..], b"buyEscrowed");
}

#[test]
fn each_op_is_its_number() {
    let ops = [WalletOp::Earned, WalletOp::Spent, WalletOp::Escrowed, WalletOp::Released];
    for (n, op) in ops.into_iter().chain([WalletOp::Slashed]).enumerate() {
        assert_eq!(wallet_body(op, 0, &[0; 32], &[0; 32], "").unwrap()[0] as usize, n);
    }
}

#[test]
fn a_memo_past_the_text_limit_is_refused() {
    let at = "a".repeat(MAX_MEMO);
    assert_eq!(
        wallet_body(WalletOp::Earned, 1, &[0; 32], &[0; 32], &at).unwrap().len(),
        83 + MAX_MEMO
    );
    assert!(wallet_body(WalletOp::Earned, 1, &[0; 32], &[0; 32], &(at + "a")).is_none());
}
