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

//! The STARK half of the boot aggregate: the measurement of a manifest and
//! the table a proof gives under a root. The measurement is the attestation
//! Poseidon (stark-core attest_params); the proof is under the NOX profile
//! (stark-core nox_params). The builder measures with these same functions.

use alloc::vec::Vec;

use nonos_stark_set::air::{measure_capsule, verify_aggregate, Poseidon, RATE};
use nonos_stark_set::attest_params::LOG_ROUNDS;
use nonos_stark_set::field::{Fp, P};
use nonos_stark_set::nox_params::{CHALLENGE_FIELD_BITS, GRIND_BITS, LOG_BLOWUP, N_QUERIES};

use super::record::conjectured_bits;

pub const BITS: u16 =
    conjectured_bits(N_QUERIES as u32, LOG_BLOWUP, GRIND_BITS, CHALLENGE_FIELD_BITS);

pub fn hasher() -> Poseidon {
    Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE])
}

/// A digest as the aggregate table carries it, each lane little-endian.
pub fn digest_bytes(d: [Fp; RATE]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, lane) in d.iter().enumerate() {
        out[i * 8..i * 8 + 8].copy_from_slice(&lane.value().to_le_bytes());
    }
    out
}

/// The inverse, refusing a lane outside the field rather than reducing it.
pub fn digest_lanes(b: &[u8; 32]) -> Option<[Fp; RATE]> {
    let mut out = [Fp::ZERO; RATE];
    for (i, lane) in out.iter_mut().enumerate() {
        let mut w = [0u8; 8];
        w.copy_from_slice(&b[i * 8..i * 8 + 8]);
        let v = u64::from_le_bytes(w);
        if v >= P {
            return None;
        }
        *lane = Fp::from_u64(v);
    }
    Some(out)
}

/// The measurement of each manifest, in order.
pub fn measure_manifests(manifests: &[&[u8]]) -> Vec<[u8; 32]> {
    let h = hasher();
    manifests.iter().map(|m| digest_bytes(measure_capsule(&h, m))).collect()
}

/// The table `blob` attests under `root`, or None when the blob is malformed,
/// the root is not a field digest, or the proof does not hold.
pub fn table(blob: &[u8], root: &[u8; 32]) -> Option<Vec<[u8; 32]>> {
    let root = digest_lanes(root)?;
    let h = hasher();
    let t = verify_aggregate(&h, LOG_ROUNDS, root, blob)?;
    Some(t.iter().map(|e| e.measurement).collect())
}
