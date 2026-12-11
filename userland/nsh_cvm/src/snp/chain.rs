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

//! The endorsement key certificate against the pinned keys: a VCEK must
//! be signed by a pinned ASK, a VLEK by a pinned ASVK, of a generation the
//! policy accepts. The pinned ASK and ASVK are trusted as bytes; that the
//! ARK signed them is shown by the proofs, not checked at each login.

use super::policy::KeyKind;
use super::product::{Product, Tcb};
use super::refusal::SnpRefusal;
use crate::x509::{parse, Cert};

/// The pinned intermediate for `kind` in `product`.
fn issuer(product: Product, kind: KeyKind) -> &'static [u8] {
    match kind {
        KeyKind::Vcek => product.ask(),
        KeyKind::Vlek => product.asvk(),
    }
}

/// The first accepted generation whose pinned key of `kind` signed `cert`.
fn signer(cert: &Cert<'_>, kind: KeyKind, accepted: &[(Product, Tcb)]) -> Option<Product> {
    accepted.iter().map(|a| a.0).find(|&p| match parse(issuer(p, kind)) {
        Some(i) => cert.signed_by(&i),
        None => false,
    })
}

/// The generation that endorsed `cert` as the kind the report names.
/// `KeyKind` when only the key of the other kind signed it.
pub fn endorse(
    cert: &Cert<'_>,
    kind: KeyKind,
    accepted: &[(Product, Tcb)],
) -> Result<Product, SnpRefusal> {
    if let Some(p) = signer(cert, kind, accepted) {
        return Ok(p);
    }
    let other = match kind {
        KeyKind::Vcek => KeyKind::Vlek,
        KeyKind::Vlek => KeyKind::Vcek,
    };
    match signer(cert, other, accepted) {
        Some(_) => Err(SnpRefusal::KeyKind),
        None => Err(SnpRefusal::Chain),
    }
}
