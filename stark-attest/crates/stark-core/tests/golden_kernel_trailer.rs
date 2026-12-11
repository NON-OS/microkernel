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

//! The kernel attestation profile stays byte-for-byte what it is. Any other
//! proof profile added to this crate must leave these three facts true: the
//! verifier accepts the real enrolled kernel trailer in `web/` under
//! `attest_params`, refuses it with one bit flipped, and the prover output
//! for a fixed set is the exact bytes pinned below.

use nonos_stark::air::{build_attestation_trailer, verify_attestation_trailer, Poseidon, RATE};
use nonos_stark::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};
use nonos_stark::field::Fp;

const TRAILER: &[u8] = include_bytes!("../../../web/trailer.bin");
const ROOT: &[u8] = include_bytes!("../../../web/root.bin");
const CONTEXT: &[u8] = include_bytes!("../../../web/context.bin");

/// BLAKE3 of the trailer `pinned_trailer` builds, recorded from this crate
/// at the commit that added this test.
const PINNED_BLAKE3: &str = "1044a1f8dcdd5f89559ba3620f3dddb2e56abb2d5a5ea6291d93fad75ff88eb4";

fn root() -> [Fp; RATE] {
    let mut out = [Fp::ZERO; RATE];
    for (i, lane) in out.iter_mut().enumerate() {
        let mut w = [0u8; 8];
        w.copy_from_slice(&ROOT[i * 8..i * 8 + 8]);
        *lane = Fp::from_u64(u64::from_le_bytes(w));
    }
    out
}

fn hasher() -> Poseidon {
    Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE])
}

fn pinned_trailer() -> Vec<u8> {
    let images: Vec<Vec<u8>> = (0u32..16).map(|i| i.to_le_bytes().to_vec()).collect();
    let refs: Vec<&[u8]> = images.iter().map(|v| v.as_slice()).collect();
    build_attestation_trailer(
        &hasher(),
        LOG_ROUNDS,
        &refs,
        3,
        b"golden",
        N_QUERIES,
        GRIND_BITS,
        EXTRA_BLOWUP_BITS,
    )
}

#[test]
fn golden_kernel_trailer_verifies() {
    assert!(verify_attestation_trailer(&hasher(), LOG_ROUNDS, root(), N_QUERIES, TRAILER, CONTEXT));
}

#[test]
fn golden_kernel_trailer_with_one_bit_flipped_is_refused() {
    let mut t = TRAILER.to_vec();
    let at = t.len() / 2;
    t[at] ^= 1;
    assert!(!verify_attestation_trailer(&hasher(), LOG_ROUNDS, root(), N_QUERIES, &t, CONTEXT));
}

#[test]
fn kernel_profile_prover_output_is_pinned() {
    let digest = blake3::hash(&pinned_trailer()).to_hex().to_string();
    assert_eq!(digest, PINNED_BLAKE3);
}
