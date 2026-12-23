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
//! proved under the NOX profile, and the blake3 of the blob must be this one:
//! a change made for speed may only change how fast the bytes come, never
//! which. The serial and `parallel` builds run it alike.

use crate::crypto::stark::air::{build_aggregate, MeasuredSet, Poseidon, RATE};
use crate::crypto::stark::attest_params::LOG_ROUNDS;
use crate::crypto::stark::field::Fp;
use alloc::vec::Vec;

const PINNED: &str = "903d162d61949fc8cd151115ee6a4278b1441951ad3cdaf142f06924ba23fe15";
const PINNED_LEN: usize = 176_859;

#[test]
fn the_aggregate_bytes_are_the_pinned_ones() {
    let h = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let imgs: Vec<Vec<u8>> =
        (0..8).map(|k| (0..1024usize).map(|i| (i * 31 + k * 7 + 1) as u8).collect()).collect();
    let refs: Vec<&[u8]> = imgs.iter().map(|v| v.as_slice()).collect();
    let set = MeasuredSet::commit(&h, &refs);
    let caps: Vec<u64> = (0..5).map(|i| 0x19u64 | ((i as u64) << 32)).collect();
    let blob = build_aggregate(&h, LOG_ROUNDS, &set, &caps, 1).expect("the set should enroll");
    assert_eq!(blob.len(), PINNED_LEN);
    assert_eq!(blake3::hash(&blob).to_hex().as_str(), PINNED);
}
