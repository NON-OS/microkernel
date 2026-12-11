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

//! RECEIPT chunks cover a bundle in order, each frame within FRAME_MAX, and
//! a chunk that is short, empty, oversized or past its total is refused.

use nonos_proof_abi::wire::fetch::{receipt_bodies, Chunk, CHUNK_MAX, FETCH_MAGIC};
use nonos_proof_abi::wire::fetch::{RECEIPT, RECEIPT_HEAD, RECEIPT_MAX};
use nonos_proof_abi::wire::fetch::{ANCHOR, NOT_APPROVED, NOT_CONTAINER, NOT_RECEIPT, NO_RELAY};
use nonos_proof_abi::wire::fetch::{GET, PENDING, PUT, RELAY, ROUTE, STATUS};
use nonos_proof_abi::wire::{request, FRAME_MAX};

#[test]
fn receipt_bodies_cover_the_bundle_in_order() {
    for len in [1, CHUNK_MAX - 1, CHUNK_MAX, CHUNK_MAX + 1, CHUNK_MAX * 3 + 7] {
        let b: Vec<u8> = (0..len).map(|i| (i * 13) as u8).collect();
        let bodies = receipt_bodies(&b);
        assert_eq!(bodies.len(), len.div_ceil(CHUNK_MAX), "{len}");
        let mut back = Vec::new();
        for (i, body) in bodies.iter().enumerate() {
            assert!(request(FETCH_MAGIC, RECEIPT, 1, body).len() <= FRAME_MAX, "a frame fits");
            let c = Chunk::decode(body).expect("decodes");
            assert_eq!((c.total as usize, c.offset as usize), (len, back.len()));
            assert_eq!(c.last(), i + 1 == bodies.len());
            back.extend_from_slice(c.chunk);
        }
        assert_eq!(back, b);
    }
    assert!(receipt_bodies(&vec![0; RECEIPT_MAX + 1]).is_empty(), "over the cap: none");
    assert!(receipt_bodies(&[]).is_empty());
}

#[test]
fn a_chunk_that_is_short_empty_oversized_or_past_its_total_is_refused() {
    let chunk = |total: u32, offset: u32, n: usize| {
        let c = vec![1u8; n];
        Chunk { total, offset, chunk: &c }.encode()
    };
    assert!(Chunk::decode(&chunk(10, 0, 10)).is_some());
    assert!(Chunk::decode(&chunk(10, 0, 0)).is_none(), "empty");
    assert!(Chunk::decode(&chunk(10, 1, 10)).is_none(), "past its total");
    assert!(Chunk::decode(&chunk(10, u32::MAX, 1)).is_none(), "an offset that wraps");
    let max = RECEIPT_MAX as u32;
    assert!(Chunk::decode(&chunk(max + 1, 0, 1)).is_none(), "over the cap");
    assert!(Chunk::decode(&chunk(max, 0, CHUNK_MAX + 1)).is_none(), "an oversized chunk");
    for n in 0..RECEIPT_HEAD {
        assert!(Chunk::decode(&chunk(10, 0, 10)[..n]).is_none(), "short {n}");
    }
}

#[test]
fn the_op_and_the_statuses_are_distinct() {
    assert_eq!(RECEIPT, 4);
    assert!(![PUT, GET, STATUS].contains(&RECEIPT));
    let s = [NO_RELAY, PENDING, ROUTE, ANCHOR, NOT_CONTAINER, RELAY, NOT_APPROVED, NOT_RECEIPT];
    for (i, a) in s.iter().enumerate() {
        assert!(s[i + 1..].iter().all(|b| b != a), "{a}");
    }
}
