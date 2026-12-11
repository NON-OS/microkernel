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

//! Where the bytes of a membership trailer go, under the parameters every
//! verifier reads (`attest_params`). Builds a real trailer for a set of
//! `2^depth` members and prints the size of each part of its proof, the
//! figures an on-chain verifier calldata and hashing cost follow from.
//!
//! `cargo run --release --example proof_anatomy -p nonos-stark [depth...]`

use nonos_stark::air::{build_attestation_trailer, deserialize_proof_ext, Poseidon, RATE};
use nonos_stark::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};
use nonos_stark::field::Fp;

fn main() {
    let depths: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let depths = if depths.is_empty() { vec![4, 8] } else { depths };
    let hasher = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    for depth in depths {
        let images: Vec<Vec<u8>> =
            (0..1usize << depth).map(|i| (i as u32).to_le_bytes().to_vec()).collect();
        let refs: Vec<&[u8]> = images.iter().map(|v| v.as_slice()).collect();
        let started = std::time::Instant::now();
        let trailer = build_attestation_trailer(
            &hasher,
            LOG_ROUNDS,
            &refs,
            1,
            b"anatomy",
            N_QUERIES,
            GRIND_BITS,
            EXTRA_BLOWUP_BITS,
        );
        let elapsed = started.elapsed();
        let header = 9 + depth * RATE * 8 + depth.div_ceil(8);
        let proof = deserialize_proof_ext(&trailer[header..]).expect("a trailer this crate built");
        let q = &proof.queries[0];
        let fri_path_digests: usize =
            proof.fri.queries[0].layers.iter().map(|l| l.a_path.len() + l.b_path.len()).sum();
        println!(
            "depth {depth}: trailer {} B (proof {} B), proved in {:.2?}; queries {}, \
             trace width {}, trace/comp/deep paths {}/{}/{} digests, FRI layers {} \
             ({} path digests per query), final layer {} Fp2, OOD frame {} Fp2",
            trailer.len(),
            trailer.len() - header,
            elapsed,
            proof.queries.len(),
            q.trace.len(),
            q.trace_path.len(),
            q.comp_path.len(),
            q.deep_path.len(),
            proof.fri.roots.len(),
            fri_path_digests,
            proof.fri.final_layer.len(),
            proof.ood_frame.len(),
        );
    }
}
