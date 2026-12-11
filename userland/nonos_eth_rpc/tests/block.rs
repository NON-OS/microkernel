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
//! One block number and hash: the request, and the answer read strictly.

use nonos_eth_rpc::{object_for_id, parse_block, request_block};

#[test]
fn the_request_names_the_block_and_no_transaction_bodies() {
    let r = request_block(0x1951f1d, 7);
    let want =
        br#"{"jsonrpc":"2.0","method":"eth_getBlockByNumber","params":["0x1951f1d",false],"id":7}"#;
    assert_eq!(r.as_slice(), &want[..]);
}

#[test]
fn the_answer_gives_the_number_and_the_hash_not_the_parents() {
    let hash = "ab".repeat(32);
    let parent = "cd".repeat(32);
    let answer = format!(
        r#"{{"jsonrpc":"2.0","id":7,"result":{{"parentHash":"0x{parent}","number":"0x1951f1d","hash":"0x{hash}","transactions":["0x{parent}"]}}}}"#
    );
    let obj = object_for_id(answer.as_bytes(), 7).unwrap();
    assert_eq!(parse_block(obj), Some((0x1951f1d, [0xab; 32])));
}

#[test]
fn a_missing_block_or_a_malformed_field_is_none() {
    let null = br#"{"jsonrpc":"2.0","id":7,"result":null}"#;
    assert_eq!(parse_block(null), None);
    let short = br#"{"number":"0x10","hash":"0xabab"}"#;
    assert_eq!(parse_block(short), None, "a hash of two bytes");
    let hash = "ab".repeat(32);
    let wide = format!(r#"{{"number":"0x10000000000000000","hash":"0x{hash}"}}"#);
    assert_eq!(parse_block(wide.as_bytes()), None, "a number past u64");
    let nameless = format!(r#"{{"hash":"0x{hash}"}}"#);
    assert_eq!(parse_block(nameless.as_bytes()), None);
}

#[test]
fn a_mainnet_answer_reads_as_its_block() {
    // eth_getBlockByNumber(26550045, false) from a public mainnet host.
    let answer = include_bytes!("fixtures/block_26550045.json");
    let obj = object_for_id(answer, 2).unwrap();
    let mut hash = [0u8; 32];
    let want = "c7730906ff7390c136ee889127cfffdfe384961e5b595824af4e7743869fbe97";
    for (i, b) in hash.iter_mut().enumerate() {
        *b = u8::from_str_radix(&want[2 * i..2 * i + 2], 16).unwrap();
    }
    assert_eq!(parse_block(obj), Some((26_550_045, hash)));
}
