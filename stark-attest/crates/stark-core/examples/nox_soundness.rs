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

//! Prints the soundness record of the NOX profile, `bench/soundness-nox.json`,
//! from `nox_params` alone: provable bits with and without grinding, the
//! commit-phase cap and the conjectured bits, against the targets of the release.
//!
//! `cargo run --release --example nox_soundness -p nonos-stark > bench/soundness-nox.json`

use nonos_stark::nox_params::*;

fn main() {
    let s = soundness();
    println!("{{");
    println!("  \"schema\": \"stark-attest.soundness-nox.v1\",");
    println!("  \"note\": \"derived from nox_params, the NOX profile's compiled constants\",");
    println!("  \"parameters\": {{\"queries\": {N_QUERIES}, \"log_blowup\": {LOG_BLOWUP}, \"grind_bits\": {GRIND_BITS}, \"challenge_field_bits\": {CHALLENGE_FIELD_BITS}, \"max_log_domain\": {MAX_LOG_DOMAIN}, \"johnson_m\": {JOHNSON_M}}},");
    println!("  \"bits\": {{");
    println!("    \"per_query_johnson\": {:.3},", s.per_query);
    println!("    \"queries_without_grinding\": {:.3},", s.queries_without_grinding);
    println!("    \"queries_with_grinding\": {:.3},", s.queries_with_grinding);
    println!("    \"commit_phase_cap\": {:.3},", s.commit_phase);
    println!("    \"provable\": {:.3},", s.provable);
    println!("    \"provable_without_grinding\": {:.3},", s.provable_without_grinding);
    println!("    \"conjectured\": {:.3}", s.conjectured);
    println!("  }},");
    println!("  \"targets\": {{\"provable\": {PROVABLE_TARGET_BITS}, \"conjectured\": {CONJECTURED_TARGET_BITS}}},");
    println!("  \"reading\": \"provable meets the target only with grinding: {:.1} bits with, {:.1} without\"",
             s.provable, s.provable_without_grinding);
    println!("}}");
}
