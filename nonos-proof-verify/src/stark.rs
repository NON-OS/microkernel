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

//! The attestation proof of a v4 trailer, in the format its slot requires:
//! format 7 in every slot. A proof whose header names another format is
//! refused before any verifier runs; the refusals of format 7 keep the
//! reason `verify_why` gives.

use nox_verify::gate::{format_of, Format};
use nox_verify::statements::ATTEST;

use super::check::{Proof, Refused};

pub(crate) fn seven(proof: &[u8], publics: &[u64]) -> Result<Proof, Refused> {
    if format_of(proof) != Some(Format::Seven) {
        let why = "the proof names another format than 7";
        return Err(Refused::Stark(nox_verify::Refusal::Header, why));
    }
    nox_verify::verify_why(&ATTEST, proof, publics)
        .map(|()| Proof::Stark)
        .map_err(|(r, why)| Refused::Stark(r, why))
}
