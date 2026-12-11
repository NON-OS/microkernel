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

//! The soundness and cost of a membership trailer across query counts and
//! blowups, for choosing the parameters of an on-chain verifier. Each row builds a
//! real trailer (fold by 2, the engine as it is) and measures its size; the
//! bits follow from the code rate, the domain the proof was built over, and
//! the field.
//!
//! Bits per query, with code rate rho:
//! - unique decoding (provable): -log2((1 + rho) / 2), capped by the
//!   commit-phase error n / |F| over log n folding rounds;
//! - Johnson (provable): -log2(sqrt(rho) * (1 + 1 / (2m))), m = 3, capped by
//!   the commit-phase error (m + 1/2)^7 n^2 / (2 rho^(3/2) |F|) of the
//!   proximity-gap bound for Reed-Solomon codes, |F| = p^2 ~ 2^128 for Fp2;
//! - conjectured: -log2(rho), capped at 128 by the challenge field.
//! Grinding adds GRIND_BITS to each. Gas counts calldata at 16 per byte and at
//! the EIP-7623 floor of 40 per byte, and keccak256 at 100 gas per path
//! digest; field arithmetic is not yet counted.
//!
//! `cargo run --release --example soundness_table -p nonos-stark`

use nonos_stark::air::{build_attestation_trailer, deserialize_proof_ext, Poseidon, RATE};
use nonos_stark::attest_params::{GRIND_BITS, LOG_ROUNDS};
use nonos_stark::field::Fp;

/// The blowup of the AIR, in bits (soundness.json: air_blowup_bits).
const AIR_BLOWUP_BITS: u32 = 1;
const DEPTH: usize = 8;
const M: f64 = 3.0;
const FIELD_BITS: f64 = 128.0;

fn main() {
    let hasher = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let images: Vec<Vec<u8>> = (0..1u32 << DEPTH).map(|i| i.to_le_bytes().to_vec()).collect();
    let refs: Vec<&[u8]> = images.iter().map(|v| v.as_slice()).collect();
    let grind = GRIND_BITS as f64;
    println!("| queries | blowup bits | log n | unique decoding | Johnson | conjectured | trailer B | path digests | gas (16/B) | gas (40/B floor) |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for extra in [3u32, 4, 5, 6] {
        for queries in [32usize, 48, 64, 96, 128] {
            let t = build_attestation_trailer(
                &hasher, LOG_ROUNDS, &refs, 1, b"table", queries, GRIND_BITS, extra,
            );
            let header = 9 + DEPTH * RATE * 8 + DEPTH.div_ceil(8);
            let p = deserialize_proof_ext(&t[header..]).expect("a trailer this crate built");
            let log_n = p.queries[0].trace_path.len() as f64;
            let b = (AIR_BLOWUP_BITS + extra) as f64;
            let rho = (-b).exp2();
            let q = queries as f64;
            let ud_commit = FIELD_BITS - log_n - log_n.log2();
            let ud = (q * -((1.0 + rho) / 2.0).log2() + grind).min(ud_commit);
            let commit = -((M + 0.5).powi(7) * (2.0 * log_n).exp2()
                / (2.0 * rho.powf(1.5) * FIELD_BITS.exp2()))
            .log2();
            let johnson = (q * -(rho.sqrt() * (1.0 + 1.0 / (2.0 * M))).log2() + grind).min(commit);
            let conj = (q * b + grind).min(FIELD_BITS);
            let digests: usize = p
                .queries
                .iter()
                .map(|x| x.trace_path.len() + x.comp_path.len() + x.deep_path.len())
                .sum::<usize>()
                + p.fri
                    .queries
                    .iter()
                    .flat_map(|x| x.layers.iter())
                    .map(|l| l.a_path.len() + l.b_path.len())
                    .sum::<usize>();
            let hash_gas = 100 * digests;
            println!(
                "| {queries} | {b} | {log_n} | {ud:.1} | {johnson:.1} | {conj:.1} | {} | {digests} | {:.1}M | {:.1}M |",
                t.len(),
                (16 * t.len() + hash_gas) as f64 / 1e6,
                (40 * t.len() + hash_gas) as f64 / 1e6,
            );
        }
    }
}
