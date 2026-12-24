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

//! Ed25519 (RFC 8032) over the whole message, for a certificate or a
//! CertificateVerify signed with it (RFC 8410, RFC 8446 4.2.3): the key is
//! read from the signer's SubjectPublicKeyInfo, and the check is the crypto
//! pool's OP_ED25519_VERIFY, or the same strict check in the caller with
//! `inproc-crypto`.

/// The DER of an Ed25519 SubjectPublicKeyInfo ahead of its key (RFC 8410
/// section 4): id-Ed25519 with no parameters, then a bit string of 32 bytes.
const SPKI_HEAD: [u8; 12] =
    [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];

/// The key of an Ed25519 SubjectPublicKeyInfo, which is 44 bytes in all.
pub fn spki_key(spki: &[u8]) -> Option<&[u8; 32]> {
    if spki.len() != SPKI_HEAD.len() + 32 || spki[..SPKI_HEAD.len()] != SPKI_HEAD {
        return None;
    }
    spki[SPKI_HEAD.len()..].try_into().ok()
}

/// Whether `sig` is the Ed25519 signature of `msg` by the key of `spki`; a
/// key that is not Ed25519 or a signature that is not 64 bytes fails.
pub fn verify_ed25519(spki: &[u8], msg: &[u8], sig: &[u8]) -> super::crypto_port::Checked {
    let Some(key) = spki_key(spki) else {
        return Ok(false);
    };
    let Ok(sig) = <&[u8; 64]>::try_from(sig) else {
        return Ok(false);
    };
    #[cfg(feature = "inproc-crypto")]
    {
        Ok(super::crypto_inproc::ed25519(key, sig, msg))
    }
    #[cfg(not(feature = "inproc-crypto"))]
    {
        let mut body = alloc::vec::Vec::new();
        if body.try_reserve_exact(96 + msg.len()).is_err() {
            return Ok(false);
        }
        body.extend_from_slice(key);
        body.extend_from_slice(sig);
        body.extend_from_slice(msg);
        super::crypto_status::crypto_status(6, &body)
    }
}
