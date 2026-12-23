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

//! The bytes of one aggregate, pinned. Five capsules of eight measured are
//! proved with the production parameters, and the blake3 of the blob must be
//! the one the prover gave before its composition, DEEP, FRI fold, Merkle and
//! Keccak paths were rewritten for speed: a rewrite may only change how fast
//! the bytes come, never which. The serial and `parallel` builds run it alike.

use crate::crypto::stark::air::{build_aggregate, MeasuredSet, Poseidon, RATE};
use crate::crypto::stark::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};
use crate::crypto::stark::field::Fp;
use alloc::vec::Vec;

const PINNED: &str = "6b39d7653ca4a75b9fb845237261a1c7f6231c2272edcdf5f5847d4c3b1fad69";
const PINNED_LEN: usize = 367_159;

#[test]
fn the_aggregate_bytes_are_the_pinned_ones() {
    let h = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let imgs: Vec<Vec<u8>> =
        (0..8).map(|k| (0..1024usize).map(|i| (i * 31 + k * 7 + 1) as u8).collect()).collect();
    let refs: Vec<&[u8]> = imgs.iter().map(|v| v.as_slice()).collect();
    let set = MeasuredSet::commit(&h, &refs);
    let caps: Vec<u64> = (0..5).map(|i| 0x19u64 | ((i as u64) << 32)).collect();
    let blob =
        build_aggregate(&h, LOG_ROUNDS, &set, &caps, 1, N_QUERIES, GRIND_BITS, EXTRA_BLOWUP_BITS)
            .expect("the set should enroll");
    assert_eq!(blob.len(), PINNED_LEN);
    assert_eq!(blake3::hash(&blob).to_hex().as_str(), PINNED);
}
