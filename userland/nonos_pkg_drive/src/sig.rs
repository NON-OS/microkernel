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

//! The signatures of the header: an ed25519 and an ML-DSA-65 signature over the
//! signed part (bytes 0..256), both required, against the keys the reader
//! is given, which are the trust anchor that signs capsules. And the
//! the floor of the serial, so an older signed image is refused.

use crate::error::Error;
use crate::header::Header;
use crate::layout::{ED25519_AT, ED25519_BYTES, HEADER_BYTES, MLDSA65_AT, MLDSA65_BYTES, SIGNED_BYTES};

/// The keys the header of a drive is checked against.
pub struct Keys<'k> {
    pub ed25519: &'k [u8; 32],
    pub mldsa65: &'k [u8; nonos_mldsa65::PUBLIC_LEN],
}

/// Both signatures in `block`, the header HEADER_BYTES, over its signed
/// part. Either one failing refuses the drive.
pub fn verify(block: &[u8], keys: &Keys) -> Result<(), Error> {
    let block = block.get(..HEADER_BYTES).ok_or(Error::Length)?;
    let signed = &block[..SIGNED_BYTES];
    let ed: &[u8; ED25519_BYTES] = block[ED25519_AT..ED25519_AT + ED25519_BYTES].try_into().map_err(|_| Error::Length)?;
    let ml: &[u8; MLDSA65_BYTES] = block[MLDSA65_AT..MLDSA65_AT + MLDSA65_BYTES].try_into().map_err(|_| Error::Length)?;
    let ed_ok = nonos_ed25519::verify(keys.ed25519, signed, &nonos_ed25519::Signature::from_bytes(ed));
    if !ed_ok || !nonos_mldsa65::verify(keys.mldsa65, signed, ml) {
        return Err(Error::Signature);
    }
    Ok(())
}

/// The serial of the header against the floor the kernel records for its role.
pub fn at_least(h: &Header, floor: u64) -> Result<(), Error> {
    if h.serial < floor {
        return Err(Error::Rollback);
    }
    Ok(())
}

/// The header of a drive, taken only once it verifies: both signatures over the
/// signed part, then its shape (magic, version, role, domain, geometry), then
/// the serial against `floor`. The role (byte 12), the table and the group
/// list digests and the serial all lie in the signed part, so a models
/// image cannot pass as packages, and the roots a reader is handed are the
//those of / signer. Pure and no_std: the kernel calls it before it keeps a drive.
pub fn verify_header(block: &[u8], keys: &Keys, floor: u64) -> Result<Header, Error> {
    verify(block, keys)?;
    let h = Header::parse(block)?;
    at_least(&h, floor)?;
    Ok(h)
}
