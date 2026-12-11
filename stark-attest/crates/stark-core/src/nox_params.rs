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

//! The soundness parameters of the NOX proof profile, read by its prover, its
//! verifier and the on-chain verifier alike, as `attest_params` is for the
//! kernel profile, which keeps its own values and is not changed by these.
//!
//! The target (SC-7 in docs/release/0.9.4/security.md): at least 100 provable
//! bits under the Johnson bound, the commit-phase error of the proximity-gap
//! bound included, and at least 128 conjectured bits. The derivation is in
//! docs/security/stark-transcripts.md; the test below recomputes both from
//! these constants and fails the build when either falls below the target.
//! Changing any value re-defines what every NOX proof verifies against.

/// Independent query positions, shared by the DEEP checks and FRI.
pub const N_QUERIES: usize = 32;
/// The code rate is `2^-LOG_BLOWUP`: the AIR bit plus five more.
pub const LOG_BLOWUP: u32 = 6;
/// Proof-of-work bits ground before the query positions are drawn.
pub const GRIND_BITS: u32 = 16;
/// Bits of the challenge field `Fp4`, rounded down: `4 * log2(p)`.
pub const CHALLENGE_FIELD_BITS: u32 = 255;
/// The largest evaluation domain, `2^MAX_LOG_DOMAIN`, the profile proves over.
pub const MAX_LOG_DOMAIN: u32 = 24;
/// The Johnson-regime multiplicity parameter of the bound.
pub const JOHNSON_M: u32 = 3;
/// The provable target in bits.
pub const PROVABLE_TARGET_BITS: u32 = 100;
/// The conjectured target in bits.
pub const CONJECTURED_TARGET_BITS: u32 = 128;

#[cfg(test)]
mod tests {
    use super::*;

    /// Provable bits: the query phase under the Johnson bound plus grinding,
    /// capped by the commit-phase error at the largest domain.
    fn provable_bits() -> f64 {
        let b = LOG_BLOWUP as f64;
        let m = JOHNSON_M as f64;
        let per_query = b / 2.0 - (1.0 + 1.0 / (2.0 * m)).log2();
        let queries = N_QUERIES as f64 * per_query + GRIND_BITS as f64;
        // (m + 1/2)^7 n^2 / (2 rho^(3/2) |F|), as bits.
        let commit = CHALLENGE_FIELD_BITS as f64 + 1.0
            - 1.5 * b
            - 2.0 * MAX_LOG_DOMAIN as f64
            - 7.0 * (m + 0.5).log2();
        queries.min(commit)
    }

    fn conjectured_bits() -> f64 {
        (N_QUERIES as f64 * LOG_BLOWUP as f64 + GRIND_BITS as f64).min(CHALLENGE_FIELD_BITS as f64)
    }

    #[test]
    fn provable_target_met() {
        let bits = provable_bits();
        assert!(bits >= PROVABLE_TARGET_BITS as f64, "provable {bits:.1} bits");
    }

    #[test]
    fn conjectured_target_met() {
        let bits = conjectured_bits();
        assert!(bits >= CONJECTURED_TARGET_BITS as f64, "conjectured {bits:.1} bits");
    }

    #[test]
    fn the_values() {
        // Recorded so a change shows in review: 104.9 provable, 208 conjectured.
        assert!((provable_bits() - 104.88).abs() < 0.01, "{}", provable_bits());
        assert_eq!(conjectured_bits(), 208.0);
    }
}
