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

//! Rows e and f of step 7 on the publish path (ADR 0003, verifier): the
//! quote over PCR 8 and 9 with the qualifying data of this head and this
//! developer key, signed by the key the document carries, and that key, by
//! the qualified name the TPM wrote, a publish key of the owner hierarchy.
//! Rows a to d, the parse and the receipt it sits in, are left to the caller.

use super::{binding::qualifying, consts::PUB_PCRS, name::qualified_name, Publish};
use crate::quote::{check_quote, Attest};
use crate::Refusal;

/// The refusals are those of `check_quote`, in its order, then `Signer`
/// when the signer is not the qualified name of the publish key.
pub fn check_publish<'a>(p: &Publish<'a>) -> Result<Attest<'a>, Refusal> {
    let extra = qualifying(p.head, p.app_key);
    let a = check_quote(p.attest, p.signature, p.ak_public, &extra, &PUB_PCRS, &[p.pcr8, p.pcr9])?;
    if a.signer != qualified_name(p.ak_public) {
        return Err(Refusal::Signer);
    }
    Ok(a)
}
