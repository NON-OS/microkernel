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

//! The registrar step of enrolment (docs/nsh/nsh-v1-ek.md): the EK the
//! machine reports is checked against its certificate and a pinned TPM
//! vendor root, then a fresh credential is made to that EK for the AK the
//! machine names. Only a TPM holding both keys can recover it, so a machine
//! that answers with it proves its AK lives in that TPM. The operator keeps
//! the AK and a digest of the credential in an expect file; the answer is
//! judged against it.

use crate::ak::{ak_public, AkPublic};
use crate::Error;
use nsh_ek::{check_ek, make_credential, EkPublic, Root};

/// The expect file: `NSHX`, version 1, two zero bytes, the AK point, and
/// SHA-256 of the credential.
const MAGIC: &[u8; 4] = b"NSHX";
pub const EXPECT_LEN: usize = 8 + 64 + 32;

/// What the machine is sent, and what the operator keeps.
pub struct Made {
    /// TPM2B_ID_OBJECT and TPM2B_ENCRYPTED_SECRET, for ActivateCredential.
    pub blob: Vec<u8>,
    pub secret: Vec<u8>,
    pub expect: [u8; EXPECT_LEN],
    /// The pinned root the EK certificate leads to.
    pub root: &'static str,
    pub ak: AkPublic,
}

/// The EK of the machine: its public area, its certificate and the
/// intermediates that lead from it to one of `roots`.
pub struct Ek<'a> {
    pub area: &'a [u8],
    pub cert: &'a [u8],
    pub cas: &'a [&'a [u8]],
    pub roots: &'a [Root],
}

/// Makes the credential `credential` for the AK in `ak_area` to `ek`, once
/// its certificate leads to one of its roots (`nsh_ek::ROOTS` in use).
pub fn credential(
    ek: &Ek<'_>,
    ak_area: &[u8],
    credential: &[u8; 32],
    random: &[u8; 64],
) -> Result<Made, Error> {
    let public = EkPublic::parse(ek.area).ok_or(Error::Value("EK public area"))?;
    let root = check_ek(ek.cert, ek.cas, &public, ek.roots).map_err(Error::Ek)?;
    let ak = ak_public(ak_area)?;
    let made = make_credential(&public, &ak.name, credential, random).ok_or(Error::Randomness)?;
    let mut expect = [0u8; EXPECT_LEN];
    expect[..4].copy_from_slice(MAGIC);
    expect[4..6].copy_from_slice(&1u16.to_le_bytes());
    expect[8..72].copy_from_slice(&ak.point);
    expect[72..].copy_from_slice(&nonos_hash::sha256(credential));
    Ok(Made { blob: made.blob, secret: made.secret, expect, root, ak })
}

/// The AK point the expect file names, when `answer` is the credential it
/// was made with; `Error::Activation` for any other answer.
pub fn activated(expect: &[u8], answer: &[u8]) -> Result<[u8; 64], Error> {
    let e: &[u8; EXPECT_LEN] = expect.try_into().map_err(|_| Error::Value("expect file"))?;
    if &e[..4] != MAGIC || e[4..8] != [1, 0, 0, 0] {
        return Err(Error::Value("expect file"));
    }
    let digest = nonos_hash::sha256(answer);
    let same = digest.iter().zip(&e[72..]).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0;
    match same && answer.len() == 32 {
        true => e[8..72].try_into().map_err(|_| Error::Value("expect file")),
        false => Err(Error::Activation),
    }
}
