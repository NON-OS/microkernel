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

//! What INTENT admits before it reads the chain: a call of its kind, no ETH
//! sent with any kind, and a ShieldClaim only to its sender.

use nonos_settle_proto::{admitted, Intent, KINDS};

const FROM: [u8; 20] = [6; 20];

/// A call of `kind` by its first selector, with two whole words.
fn call(kind: u8) -> Intent {
    let k = KINDS.iter().find(|k| k.id == kind).unwrap();
    let mut calldata = k.calls[0].1.to_be_bytes().to_vec();
    calldata.extend_from_slice(&[0; 64]);
    Intent { chain_id: 1, kind, from: FROM, value: 0, calldata }
}

fn claim(asset: u8, to: [u8; 20]) -> Intent {
    let mut i = call(20);
    i.calldata.truncate(4);
    i.calldata.extend_from_slice(&[[0; 31].as_slice(), &[asset], &[0; 12], &to].concat());
    i
}

#[test]
fn no_kind_is_admitted_with_eth_sent() {
    for k in KINDS.iter().filter(|k| k.id != 20) {
        let i = call(k.id);
        assert_eq!(admitted(&i).map(|k| k.id), Some(k.id), "kind {}", k.id);
        for value in [1, 10u128.pow(18), u128::MAX] {
            assert!(
                admitted(&Intent { value, ..i.clone() }).is_none(),
                "kind {} with {value}",
                k.id
            );
        }
    }
    assert!(admitted(&claim(1, FROM)).is_some());
    assert!(admitted(&Intent { value: 1, ..claim(1, FROM) }).is_none(), "a claim too");
}

#[test]
fn a_claim_pays_only_its_sender_and_a_call_only_its_kind() {
    assert!(admitted(&claim(0, FROM)).is_some(), "ETH");
    assert!(admitted(&claim(2, FROM)).is_none(), "no third asset");
    assert!(admitted(&claim(1, [7; 20])).is_none(), "paid to another");
    assert!(admitted(&Intent { kind: 2, ..call(1) }).is_none(), "a selector of another kind");
    assert!(admitted(&Intent { kind: 0, ..call(1) }).is_none());
    let mut cut = call(1);
    cut.calldata.pop();
    assert!(admitted(&cut).is_none(), "a word cut short");
}
