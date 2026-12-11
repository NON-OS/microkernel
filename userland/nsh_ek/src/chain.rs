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

//! The EK certificate against the pinned TPM vendor roots. A manufacturer
//! certifies each EK it provisions, under a manufacturing CA it signs with
//! its root. The client of enrolment holds the roots; the intermediates
//! come with the request, read from the AIA URL of the EK certificate, and
//! are trusted only once a pinned root has signed them. The key in the
//! certificate must be exactly the EK whose public area the TPM returned,
//! so the credential goes to the key the vendor vouched for.

use crate::public::EkPublic;
use nsh_cvm::x509::{parse, Cert, Key};

/// A pinned root: its name as the refusals and the operator see it.
pub struct Root {
    pub name: &'static str,
    pub der: &'static [u8],
}

/// Infineon OPTIGA RSA and ECC, and AMD fTPM, as the vendors serve them
/// (docs/nsh/nsh-v1-ek.md, "The pinned roots").
pub const ROOTS: [Root; 3] = [
    Root { name: "Infineon OPTIGA RSA Root CA", der: include_bytes!("../roots/infineon-rsa.der") },
    Root { name: "Infineon OPTIGA ECC Root CA", der: include_bytes!("../roots/infineon-ecc.der") },
    Root { name: "AMD fTPM", der: include_bytes!("../roots/amd-ftpm.der") },
];

/// The most intermediates a chain may pass through.
pub const MAX_DEPTH: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EkRefusal {
    /// The EK certificate or an intermediate does not parse.
    Cert,
    /// The key in the EK certificate is not the EK the TPM returned.
    Key,
    /// No path of at most two given intermediates leads to a root held.
    Chain,
}

/// Whether the certificate key is `ek`: the modulus with exponent 65537,
/// or the uncompressed P-256 point.
fn same_key(cert: &Cert<'_>, ek: &EkPublic) -> bool {
    match (cert.key, ek) {
        (Key::Rsa { n, e }, EkPublic::Rsa(m)) => n == m && e == [1, 0, 1],
        (Key::P256(q), EkPublic::Ecc(x, y)) => q[0] == 4 && &q[1..33] == x && &q[33..] == y,
        _ => false,
    }
}

/// Whether `cert` leads to one of `roots` through at most `depth` of
/// `mids`; the index of that root.
fn leads(cert: &Cert<'_>, mids: &[Cert<'_>], roots: &[Cert<'_>], depth: usize) -> Option<usize> {
    if let Some(i) = roots.iter().position(|r| cert.signed_by(r)) {
        return Some(i);
    }
    if depth == 0 {
        return None;
    }
    mids.iter().filter(|m| cert.signed_by(m)).find_map(|m| leads(m, mids, roots, depth - 1))
}

/// Checks the EK certificate `ek_cert` for `ek` through `intermediates` to
/// one of `roots` (`ROOTS` in use); the name of the root it reaches.
pub fn check_ek(
    ek_cert: &[u8],
    intermediates: &[&[u8]],
    ek: &EkPublic,
    roots: &[Root],
) -> Result<&'static str, EkRefusal> {
    let cert = parse(ek_cert).ok_or(EkRefusal::Cert)?;
    let mids = intermediates
        .iter()
        .map(|m| parse(m))
        .collect::<Option<alloc::vec::Vec<_>>>()
        .ok_or(EkRefusal::Cert)?;
    if !same_key(&cert, ek) {
        return Err(EkRefusal::Key);
    }
    let pinned = roots
        .iter()
        .map(|r| parse(r.der))
        .collect::<Option<alloc::vec::Vec<_>>>()
        .ok_or(EkRefusal::Cert)?;
    let i = leads(&cert, &mids, &pinned, MAX_DEPTH).ok_or(EkRefusal::Chain)?;
    Ok(roots[i].name)
}
