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

//! The ServerKeyExchange signature: the one step of the first flight that
//! ties the ECDHE share to the key in the relay's certificate.

extern crate alloc;

use alloc::vec::Vec;

use super::constants::*;
use super::error::Tls12Error;
use super::server::KeyExchange;

/// The ServerKeyExchange signature over client random, server random and
/// the ECDHE parameters, under the leaf certificate's RSA key, by the crypto
/// pool's RSA verify. This is what proves the relay holds the key of the
/// certificate the CERTS cell will vouch for.
pub(super) fn verify(
    leaf: &[u8],
    client_random: &[u8; 32],
    server_random: &[u8; 32],
    ske: &KeyExchange,
) -> Result<(), Tls12Error> {
    let spki = super::spki::spki(leaf).ok_or(Tls12Error::Malformed)?;
    let mut signed = Vec::with_capacity(64 + ske.params.len());
    signed.extend_from_slice(client_random);
    signed.extend_from_slice(server_random);
    signed.extend_from_slice(&ske.params);
    // verify_rsa's scheme: 0 PKCS#1 v1.5, 1 PSS; its hash: 0 SHA-256, 1 SHA-384.
    let (scheme, hashid) = match ske.scheme {
        SIG_RSA_PKCS1_SHA256 => (0, 0),
        SIG_RSA_PSS_SHA256 => (1, 0),
        SIG_RSA_PKCS1_SHA384 => (0, 1),
        SIG_RSA_PSS_SHA384 => (1, 1),
        _ => return Err(Tls12Error::Unoffered),
    };
    let digest: Vec<u8> = if hashid == 0 {
        crate::crypto::sha256(&signed).map_err(|_| Tls12Error::Crypto)?.to_vec()
    } else {
        crate::crypto::sha384::sha384(&[&signed]).to_vec()
    };
    if nonos_tls::verify_rsa(scheme, hashid, spki, &ske.signature, &digest) {
        Ok(())
    } else {
        Err(Tls12Error::Signature)
    }
}
