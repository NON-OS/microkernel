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
//! HEAD: a settled block number and hash, for the refBlock of a registration.

use nonos_settle_proto::{callers, Head, HEAD_DEPTH, HEAD_LEN, OP_HEAD, OP_PURCHASED};

#[test]
fn the_reply_is_the_number_then_the_hash() {
    let h = Head { number: 26_550_773, hash: [0x5a; 32] };
    let b = h.encode();
    assert_eq!((b.len(), &b[..8]), (HEAD_LEN, &26_550_773u64.to_le_bytes()[..]));
    assert_eq!(Head::parse(&b), Some(h));
    assert_eq!(Head::parse(&b[1..]), None);
    assert_eq!(Head::parse(&[&b[..], &[0]].concat()), None);
}

#[test]
fn it_is_op_14_a_few_blocks_deep_for_the_readers() {
    assert_eq!(OP_HEAD, 14);
    assert!((1..=12).contains(&HEAD_DEPTH), "settled, and well inside blockhash's 256");
    assert_eq!(callers(OP_HEAD), callers(OP_PURCHASED));
    assert!(callers(OP_HEAD).unwrap().contains(&b"app.nonos_wallet".as_slice()));
}
