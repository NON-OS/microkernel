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

//! Prints the soundness record of the kernel attestation profile,
//! `bench/soundness.json`, from `attest_params`. The profile draws two
//! independent sets of `N_QUERIES` positions, the DEEP checks from the STARK
//! transcript and FRI from its own, and grinding binds only the FRI set
//! (docs/security/stark-transcripts.md); so each regime is given per set, and
//! the figure of the profile is that of the weaker set.
//!
//! `cargo run --release --example kernel_soundness -p nonos-stark > bench/soundness.json`

use nonos_stark::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};

/// The blowup bit of the AIR and the membership tree depth of the record.
const AIR_BLOWUP_BITS: u32 = 1;
const TREE_DEPTH: u32 = 8;
/// log2 of the evaluation domain the trailer of a 2^8 set is proved over
/// (examples/proof_anatomy.rs).
const LOG_DOMAIN: f64 = 16.0;
const FIELD_BITS: f64 = 128.0;
const M: f64 = 3.0;

fn set(name: &str, model: &str, per: f64, deep: f64, fri: f64, extra: &str) -> String {
    format!(
        "  \"{name}\": {{\"model\": \"{model}\", \"per_query\": {per:.3},{extra} \"deep_set\": {deep:.3}, \"fri_set\": {fri:.3}, \"profile\": {:.3}}},",
        deep.min(fri)
    )
}

fn main() {
    let b = (AIR_BLOWUP_BITS + EXTRA_BLOWUP_BITS) as f64;
    let (q, g) = (N_QUERIES as f64, GRIND_BITS as f64);
    let rho = (-b).exp2();
    let ud = -((1.0 + rho) / 2.0).log2();
    let ud_cap = FIELD_BITS - LOG_DOMAIN - LOG_DOMAIN.log2();
    let jo = b / 2.0 - (1.0 + 1.0 / (2.0 * M)).log2();
    let jo_cap = FIELD_BITS + 1.0 - 1.5 * b - 2.0 * LOG_DOMAIN - 7.0 * (M + 0.5).log2();
    let (deep_ud, fri_ud) = ((q * ud).min(ud_cap), (q * ud + g).min(ud_cap));
    let (deep_jo, fri_jo) = ((q * jo).min(jo_cap), (q * jo + g).min(jo_cap));
    let (deep_ld, fri_ld) = ((q * b).min(FIELD_BITS), (q * b + g).min(FIELD_BITS));
    println!("{{");
    println!("  \"schema\": \"stark-attest.soundness.v2\",");
    println!("  \"note\": \"derived from attest_params by examples/kernel_soundness.rs\",");
    println!("  \"parameters\": {{\"log_rounds\": {LOG_ROUNDS}, \"poseidon_rounds\": {}, \"queries\": {N_QUERIES}, \"grind_bits\": {GRIND_BITS}, \"air_blowup_bits\": {AIR_BLOWUP_BITS}, \"extra_blowup_bits\": {EXTRA_BLOWUP_BITS}, \"total_blowup_bits\": {}, \"tree_depth\": {TREE_DEPTH}}},", 1u32 << LOG_ROUNDS, AIR_BLOWUP_BITS + EXTRA_BLOWUP_BITS);
    println!("  \"query_sets\": \"two independent sets of {N_QUERIES} positions, the DEEP checks from the STARK transcript and FRI from its own; grinding binds the FRI set only; a proof is as sound as its weaker set\",");
    println!(
        "{}",
        set(
            "unique_decoding",
            "provable floor, delta = (1 - rate) / 2, capped by n / |F| per fold",
            ud,
            deep_ud,
            fri_ud,
            ""
        )
    );
    println!(
        "{}",
        set(
            "johnson",
            "provable, Johnson bound with m = 3, capped by the commit-phase error over Fp2",
            jo,
            deep_jo,
            fri_jo,
            &format!(" \"commit_phase_cap\": {jo_cap:.3},")
        )
    );
    println!(
        "{}",
        set(
            "list_decoding",
            "conjectured regime the deployed STARK literature analyses under",
            b,
            deep_ld,
            fri_ld,
            ""
        )
    );
    println!("  \"grinding\": {GRIND_BITS},");
    println!("  \"grinding_applies_to\": \"fri_set\",");
    println!("  \"correction\": \"the previous record added grinding to both sets as one total, 45.2 bits under unique decoding; the DEEP set has no grinding, so the profile's provable floor is {:.1} bits\",", deep_ud.min(fri_ud));
    println!("  \"verifier_cost\": {{\"note\": \"carried from the previous record, not recomputed here: 256 hash invocations, 8 per query; examples/proof_anatomy.rs measures 300 path digests per query on a 2^8 set\"}}");
    println!("}}");
}
