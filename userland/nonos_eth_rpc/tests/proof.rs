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

//! eth_getProof: the request names the address, the slots and the block;
//! the answer is read to its proof nodes and slot keys only, as mainnet
//! answered for the NOX proxy at block 26,651,102, and an answer with a
//! node too long, too many nodes, an escape or a part missing is refused.

use nonos_eth_rpc::{hex_bytes, parse_proof, request_proof, PROOF_NODES_MAX};

const ANSWER: &[u8] = include_bytes!("fixtures/get_proof_nox_26651102.json");

fn result() -> &'static [u8] {
    let at = ANSWER.windows(9).position(|w| w == b"\"result\":").unwrap();
    &ANSWER[at + 9..]
}

#[test]
fn the_request_names_address_slots_and_block() {
    let req = request_proof(&[0x0a; 20], &[[0x11; 32], [0x22; 32]], 26_651_102, 9);
    let text = String::from_utf8(req).unwrap();
    assert!(text.contains("\"method\":\"eth_getProof\""));
    assert!(text.contains(&format!(
        "\"0x{}\",[\"0x{}\",\"0x{}\"]",
        "0a".repeat(20),
        "11".repeat(32),
        "22".repeat(32)
    )));
    assert!(text.ends_with(",\"0x196a9de\"],\"id\":9}"), "{text}");
}

#[test]
fn the_mainnet_answer_reads_to_its_nodes_and_keys() {
    let got = parse_proof(result(), 2).unwrap();
    assert_eq!(got.account.len(), 9);
    assert_eq!(got.storage.len(), 2);
    assert_eq!(got.storage[0].0[..4], [0x36, 0x08, 0x94, 0xa1]);
    assert_eq!(got.storage[0].1.len(), 5);
    assert_eq!(got.storage[1].0[31], 0xff);
    assert_eq!(got.storage[1].1.len(), 4);
    let first = hex_bytes(b"0xf90211").unwrap();
    assert!(got.account[0].starts_with(&first), "the root node as sent");
}

#[test]
fn more_storage_proofs_than_asked_are_refused() {
    assert!(parse_proof(result(), 1).is_none());
}

#[test]
fn an_answer_not_whole_is_refused() {
    let text = core::str::from_utf8(result()).unwrap();
    let node = format!("\"0x{}\"", "ab".repeat(1025));
    let many = format!("[{}]", vec!["\"0xc0\""; PROOF_NODES_MAX + 1].join(","));
    let bad = [
        text.replacen("\"accountProof\":[\"0x", &format!("\"accountProof\":[{node},\"0x"), 1),
        text.replacen("\"accountProof\":[", &format!("\"accountProof\":{many},\"x\":["), 1),
        text.replacen("\"accountProof\":[\"0x", "\"accountProof\":[\"\\u0030x", 1),
        text.replacen("\"accountProof\":[\"0x", "\"accountProof\":[\"0xzz", 1),
        text.replacen("\"storageProof\"", "\"storageProofs\"", 1),
        text.replacen("\"key\":\"0x", "\"key\":\"0x0101", 1),
    ];
    for (i, b) in bad.iter().enumerate() {
        assert!(parse_proof(b.as_bytes(), 2).is_none(), "case {i}");
    }
}
