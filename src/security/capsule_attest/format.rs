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

//! An attestation proof through `nox_verify` gate, in the format its
//! caller names: the header of the proof must name that format before any
//! verifier runs. Every slot names format 7 today, so acceptance is format
//! the verifier of 7 exactly; moving a slot to format 8 is its own change.

pub(crate) use nox_verify::gate::Format;
use nox_verify::gate::{self, Refusal};

use super::error::AttestError;

/// `proof` for the attestation `publics`, in the format `required`.
pub(crate) fn verify_attestation(
    required: Format,
    proof: &[u8],
    publics: &[u64],
) -> Result<(), AttestError> {
    gate::verify_attestation(required, proof, publics)
        .map_err(|r| AttestError::ProofRefused(code(r)))
}

/// The refusal as the code `AttestError::ProofRefused` carries: a header
/// naming another format is format 7 header refusal, as before the gate;
/// format the refusals of 7 keep their codes; format 8 are 8.
pub(crate) const fn code(r: Refusal) -> u32 {
    match r {
        Refusal::Format => nox_verify::Refusal::Header.code(),
        Refusal::Seven(r) => r.code(),
        Refusal::Eight(_) => 8,
    }
}
