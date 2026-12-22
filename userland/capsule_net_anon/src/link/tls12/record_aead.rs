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

//! `Direction::seal` and `open`: a record protected under the AEAD of the
//! suite, the nonce and additional data built per RFC 5288 3 for AES-GCM
//! and RFC 7905 2 for ChaCha20-Poly1305.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{decrypt_aad_into, encrypt_aad_into};

use super::super::constants::{PLAINTEXT_MAX, SUITE_CHACHA20, TAG, VERSION};
use super::super::error::Tls12Error;
use super::Direction;

/// AES-GCM per-record explicit nonce, carried in front of the ciphertext.
const EXPLICIT: usize = 8;

impl Direction {
    /// Protect `body`, at most one fragment, as a whole record.
    pub fn seal(&mut self, kind: u8, body: &[u8]) -> Result<Vec<u8>, Tls12Error> {
        if body.len() > PLAINTEXT_MAX {
            return Err(Tls12Error::TooLarge);
        }
        let nonce = self.nonce(None);
        let aad = self.aad(kind, body.len());
        let mut frame = Vec::with_capacity(4 + aad.len() + body.len());
        frame.extend_from_slice(&(aad.len() as u32).to_le_bytes());
        frame.extend_from_slice(&aad);
        frame.extend_from_slice(body);
        let mut sealed = vec![0u8; body.len() + TAG];
        let n = encrypt_aad_into(self.algo(), &self.key, &nonce, &frame, &mut sealed[..]);
        crate::crypto::wipe::wipe(&mut frame);
        if n != sealed.len() as i64 {
            return Err(Tls12Error::Crypto);
        }
        let explicit = if self.suite == SUITE_CHACHA20 { 0 } else { EXPLICIT };
        let len = explicit + sealed.len();
        let mut out = Vec::with_capacity(5 + len);
        out.push(kind);
        out.extend_from_slice(&VERSION.to_be_bytes());
        out.extend_from_slice(&(len as u16).to_be_bytes());
        if explicit != 0 {
            out.extend_from_slice(&self.seq.to_be_bytes());
        }
        out.extend_from_slice(&sealed);
        self.seq = self.seq.checked_add(1).ok_or(Tls12Error::Crypto)?;
        Ok(out)
    }

    /// Open the body of a protected record of type `kind`. A body that does
    /// not authenticate, or is shorter than its nonce and tag, is refused.
    pub fn open(&mut self, kind: u8, body: &[u8]) -> Result<Vec<u8>, Tls12Error> {
        let (explicit, sealed) = if self.suite == SUITE_CHACHA20 {
            (None, body)
        } else {
            if body.len() < EXPLICIT {
                return Err(Tls12Error::Malformed);
            }
            let mut e = [0u8; 8];
            e.copy_from_slice(&body[..EXPLICIT]);
            (Some(e), &body[EXPLICIT..])
        };
        if sealed.len() < TAG || sealed.len() - TAG > PLAINTEXT_MAX {
            return Err(Tls12Error::Malformed);
        }
        let len = sealed.len() - TAG;
        let nonce = self.nonce(explicit);
        let aad = self.aad(kind, len);
        let mut frame = Vec::with_capacity(4 + aad.len() + sealed.len());
        frame.extend_from_slice(&(aad.len() as u32).to_le_bytes());
        frame.extend_from_slice(&aad);
        frame.extend_from_slice(sealed);
        let mut plain = vec![0u8; len];
        let n = decrypt_aad_into(self.algo(), &self.key, &nonce, &frame, &mut plain[..]);
        if n != len as i64 {
            crate::crypto::wipe::wipe(&mut plain);
            return Err(Tls12Error::Crypto);
        }
        self.seq = self.seq.checked_add(1).ok_or(Tls12Error::Crypto)?;
        Ok(plain)
    }
}
