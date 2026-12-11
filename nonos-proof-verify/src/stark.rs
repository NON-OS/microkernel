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

//! The attestation proof of a v4 trailer, verified in the format its header
//! names: format 7 by `verify_why`, keeping the reason it gives, or format 8
//! by its own verifier. Which formats a slot accepts is the gates' rule; this
//! crate re-checks a trailer either way, as an enrollment or an audit does.

use nox_verify::gate::{self, format_of, Format};
use nox_verify::statements::ATTEST;

use super::check::{Proof, Refused};

pub(crate) fn attestation(proof: &[u8], publics: &[u64]) -> Result<Proof, Refused> {
    match format_of(proof) {
        Some(Format::Seven) => nox_verify::verify_why(&ATTEST, proof, publics)
            .map(|()| Proof::Stark)
            .map_err(|(r, why)| Refused::Stark(r, why)),
        Some(Format::Eight) => match gate::verify_attestation(Format::Eight, proof, publics) {
            Ok(()) => Ok(Proof::Stark),
            Err(gate::Refusal::Eight(r)) => Err(Refused::Stark8(r)),
            Err(_) => Err(Refused::Stark(nox_verify::Refusal::Header, "format 8 header")),
        },
        None => {
            let why = "the proof's header names no format";
            Err(Refused::Stark(nox_verify::Refusal::Header, why))
        }
    }
}
