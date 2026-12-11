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

//! Which proof formats an attestation slot accepts, one rule for every gate
//! that links this crate (the kernel spawn and self-attest gates, the
//! those of bootloader, and the boot gate here). The header of the proof names its
//! format; a format the slot does not accept is refused before any verifier
//! runs, so a slot that accepts only format 8 never runs format 7.
//!
//! Every slot accepts format 8 and, until the enrolled trailers are re-proved
//! in format 8, format 7 beside it. The acceptance of each format is exactly its
//! own verifier (`nox_verify::gate`).

use nox_verify::gate::{format_of, verify_attestation, Format, Refusal};

/// The formats every attestation slot accepts.
pub const ACCEPTED: &[Format] = &[Format::Eight, Format::Seven];

/// `proof` for the attestation `words`, in the format its header names, if
/// the slot accepts that format.
pub fn verify_slot(proof: &[u8], words: &[u64]) -> Result<(), Refusal> {
    let format = format_of(proof).filter(|f| ACCEPTED.contains(f)).ok_or(Refusal::Format)?;
    verify_attestation(format, proof, words)
}
