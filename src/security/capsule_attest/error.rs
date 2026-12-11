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

//! `AttestError`: a capsule attestation trailer missing, malformed,
//! without a policy root, rejected, or with its STARK proof refused.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttestError {
    Missing,
    Malformed,
    RootUnavailable,
    Rejected,
    /// The path folded, and the STARK proof of the same slot did not verify.
    /// Carries `nox_verify` stable refusal code, 1 to 7, for the log.
    ProofRefused(u32),
}

impl AttestError {
    pub fn as_str(&self) -> &'static str {
        match self {
            AttestError::Missing => "capsule attestation trailer missing",
            AttestError::Malformed => "capsule attestation trailer malformed",
            AttestError::RootUnavailable => "capsule attestation policy root unavailable",
            AttestError::Rejected => "capsule attestation rejected",
            AttestError::ProofRefused(_) => "capsule attestation STARK proof refused",
        }
    }
}
