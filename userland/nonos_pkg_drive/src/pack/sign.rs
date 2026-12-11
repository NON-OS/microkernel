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

//! Signing the header of a packed image: both signatures over the signed part,
//! written in their places. The keys are those of the caller; the packing tool
//! does not sign.

use crate::layout::{ED25519_AT, ED25519_BYTES, HEADER_BYTES, MLDSA65_AT, MLDSA65_BYTES, SIGNED_BYTES};

/// Signs `block`, the first HEADER_BYTES of an image. `rand` fills ML-DSA-65
/// randomness; it returns false when it cannot.
pub fn sign(
    block: &mut [u8],
    ed: &nonos_ed25519::KeyPair,
    ml: &nonos_mldsa65::SecretKey,
    rand: &mut dyn FnMut(&mut [u8]) -> bool,
) -> Result<(), nonos_mldsa65::Error> {
    assert!(block.len() >= HEADER_BYTES, "a header is {HEADER_BYTES} bytes");
    let signed = block[..SIGNED_BYTES].to_vec();
    let e = nonos_ed25519::sign(ed, &signed).to_bytes();
    let m = nonos_mldsa65::sign(ml, &signed, rand)?;
    block[ED25519_AT..ED25519_AT + ED25519_BYTES].copy_from_slice(&e);
    block[MLDSA65_AT..MLDSA65_AT + MLDSA65_BYTES].copy_from_slice(&m);
    Ok(())
}
