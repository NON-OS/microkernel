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

// The aggregate header against a depth no tree of 64-bit slots can have, and a
// count no tree of its depth can hold (NKA-2026-046). The verifier derives each
// opening's directions as `(i >> k) & 1` for k below the depth, and a depth of
// 65 or more overflowed that shift: a panic in an overflow-checked build where
// the module promises `None`.

use super::aggregate::{digest_from_bytes, parse_header, AGGREGATE_MAGIC, ENTRY, HEADER, NODE};
use super::aggregate_verify::verify_aggregate;
use super::poseidon::{Poseidon, RATE};
use crate::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};
use crate::field::{Fp, P};
use alloc::vec;
use alloc::vec::Vec;

/// A blob with `count` zero entries, `depth` zero siblings each and `tail`
/// bytes after them where the proof would be.
fn blob(count: u16, depth: u8, tail: usize) -> Vec<u8> {
    let mut b = Vec::from(&AGGREGATE_MAGIC[..]);
    b.extend_from_slice(&1u64.to_be_bytes());
    b.extend_from_slice(&count.to_be_bytes());
    b.push(depth);
    assert_eq!(b.len(), HEADER);
    let n = count as usize;
    b.extend(vec![0u8; n * ENTRY + n * depth as usize * NODE + tail]);
    b
}

#[test]
fn a_depth_past_64_is_refused_and_never_panics() {
    // The reproduction's shape: one entry, depth 67, 2235 bytes in all.
    let b = blob(1, 67, 2235 - (HEADER + ENTRY + 67 * NODE));
    assert_eq!(b.len(), 2235);
    let hasher = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let r = verify_aggregate(
        &hasher,
        LOG_ROUNDS,
        [Fp::ZERO; RATE],
        &b,
        N_QUERIES,
        GRIND_BITS,
        EXTRA_BLOWUP_BITS,
    );
    assert!(r.is_none());
    for depth in [65u8, 128, 255] {
        assert!(parse_header(&blob(1, depth, 0)).is_none(), "depth {depth}");
    }
}

#[test]
fn a_depth_up_to_64_is_read() {
    for depth in [1u8, 20, 63, 64] {
        assert!(parse_header(&blob(1, depth, 0)).is_some(), "depth {depth}");
    }
}

#[test]
fn a_count_past_the_leaves_of_its_depth_is_refused() {
    assert!(parse_header(&blob(2, 1, 0)).is_some());
    assert!(parse_header(&blob(3, 1, 0)).is_none());
    assert!(parse_header(&blob(1024, 10, 0)).is_some());
    assert!(parse_header(&blob(1025, 10, 0)).is_none());
}

#[test]
fn an_empty_table_and_a_word_past_the_modulus_are_refused() {
    assert!(parse_header(&blob(0, 1, 0)).is_none(), "a table of no entries parsed");
    let mut lanes = [0u8; 32];
    lanes[8..16].copy_from_slice(&P.to_le_bytes());
    assert!(digest_from_bytes(&lanes).is_none(), "a lane equal to the modulus parsed");
}
