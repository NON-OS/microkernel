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

//! The v4 kind table, the root word reader, the proof size bound and the
//! the canonical boundary of field, pinned (NKA-2026-161).

use super::fixture::policy;
use crate::field::{Fp, P};
use crate::leaf::Kind;
use crate::v4::{encode_v4, parse_v4, root_words, MAX_PROOF_V4};

#[test]
fn the_canonical_boundary_is_p() {
    assert_eq!(Fp::canonical(P - 1).map(Fp::value), Some(P - 1));
    assert!(Fp::canonical(P).is_none(), "P itself is not canonical");
    assert!(Fp::canonical(u64::MAX).is_none());
    assert_eq!(Fp::canonical(0).map(Fp::value), Some(0));
}

#[test]
fn from_u64_reduces_exactly_once() {
    assert_eq!(Fp::from_u64(P - 1).value(), P - 1);
    assert_eq!(Fp::from_u64(P).value(), 0);
    assert_eq!(Fp::from_u64(P + 1).value(), 1);
    assert_eq!(Fp::from_u64(u64::MAX).value(), u64::MAX - P);
    assert_eq!(Fp::from_u64(7).value(), 7);
}

#[test]
fn root_words_reads_four_little_endian_canonical_words() {
    let mut root = [0u8; 32];
    for (i, w) in [1u64, 2, P - 1, 0x0102_0304_0506_0708].iter().enumerate() {
        root[i * 8..i * 8 + 8].copy_from_slice(&w.to_le_bytes());
    }
    assert_eq!(root_words(&root), Some([1, 2, P - 1, 0x0102_0304_0506_0708]));
    let mut bad = root;
    bad[16..24].copy_from_slice(&P.to_le_bytes());
    assert_eq!(root_words(&bad), None, "a non-canonical word");
}

#[test]
fn the_proof_bound_is_256_kib_on_both_sides() {
    assert_eq!(MAX_PROOF_V4, 262_144);
    let (_, tree, _, _) = policy();
    let path = tree.trailer(0).expect("trailer");
    let at = vec![0xabu8; MAX_PROOF_V4];
    let t = encode_v4(Kind::Capsule, &path, &at).expect("the bound itself encodes");
    assert!(parse_v4(&t, Kind::Capsule, MAX_PROOF_V4).is_some(), "and parses");
    assert!(encode_v4(Kind::Capsule, &path, &vec![0u8; MAX_PROOF_V4 + 1]).is_none(), "one over");
    assert!(parse_v4(&t, Kind::Capsule, MAX_PROOF_V4 + 1).is_none(), "a gate bound over it");
}

#[test]
fn each_kind_round_trips_and_reads_as_itself_only() {
    let (_, tree, _, _) = policy();
    let path = tree.trailer(0).expect("trailer");
    let kinds = [Kind::Kernel, Kind::Capsule, Kind::Bootloader];
    for kind in kinds {
        let t = encode_v4(kind, &path, &[1, 2, 3]).expect("encode");
        let v = parse_v4(&t, kind, MAX_PROOF_V4).expect("round trip");
        assert!(v.kind == kind && v.proof == [1, 2, 3] && v.path == path.as_slice());
        for other in kinds.iter().filter(|k| **k != kind) {
            assert!(parse_v4(&t, *other, MAX_PROOF_V4).is_none(), "read as another kind");
        }
    }
    assert!(encode_v4(Kind::Pad, &path, &[1]).is_none(), "a pad slot has no trailer");
}
