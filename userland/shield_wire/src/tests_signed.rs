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

use alloc::format;

use crate::{SignedTx, SignedWhat};

fn tx() -> SignedTx {
    SignedTx {
        hash: [0xAB; 32],
        chain: 11_155_111,
        nonce: 7,
        to: [0x90; 20],
        fee_cap: 9_000,
        value: u128::MAX,
        what: SignedWhat::Deposit,
        coin: "ETH".into(),
        amount: u128::MAX,
    }
}

#[test]
fn a_signed_transaction_reads_back_as_it_was_written() {
    for what in [SignedWhat::Approval, SignedWhat::Deposit, SignedWhat::Settle] {
        let tx = SignedTx { what, ..tx() };
        assert_eq!(SignedTx::parse(&tx.line()), Some(tx));
    }
}

#[test]
fn a_cut_or_altered_line_is_no_transaction() {
    let line = tx().line();
    for (at, _) in line.match_indices('|') {
        assert_eq!(SignedTx::parse(&line[..at]), None, "{at}");
    }
    assert_eq!(SignedTx::parse(&format!("{line}|1")), None);
    for (was, now) in [("ETH", "BTC"), ("deposit", "swap"), ("|7|", "|-7|"), ("0xab", "0xa")] {
        assert_ne!(line, line.replace(was, now));
        assert_eq!(SignedTx::parse(&line.replace(was, now)), None, "{now}");
    }
}
