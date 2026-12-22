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

//! Records: the five-byte header and its body, in the clear before
//! ChangeCipherSpec and under the AEAD of the suite after it (RFC 5246 6.2,
//! RFC 5288 3 for AES-GCM, RFC 7905 2 for ChaCha20-Poly1305).

extern crate alloc;

use alloc::vec::Vec;

use super::constants::{CIPHERTEXT_MAX, PLAINTEXT_MAX, VERSION};
use super::error::Tls12Error;

/// Sealing and opening under the AEAD of the suite.
#[path = "record_aead.rs"]
mod aead;
/// The nonce and additional data each record is sealed with.
#[path = "record_nonce.rs"]
mod nonce;

/// One whole record taken off the front of `buf`: its content type and
/// body. `Ok(None)` while the record is still arriving. Any version but
/// TLS 1.2 is refused, except that a server may answer a hello on a
/// TLS 1.0 record (RFC 5246 appendix E.1), so `hello` allows 0x0301 too.
pub fn take(buf: &mut Vec<u8>, hello: bool) -> Result<Option<(u8, Vec<u8>)>, Tls12Error> {
    if buf.len() < 5 {
        return Ok(None);
    }
    let version = u16::from_be_bytes([buf[1], buf[2]]);
    if version != VERSION && !(hello && version == 0x0301) {
        return Err(Tls12Error::Malformed);
    }
    let len = usize::from(u16::from_be_bytes([buf[3], buf[4]]));
    if len == 0 || len > CIPHERTEXT_MAX {
        return Err(Tls12Error::Malformed);
    }
    if buf.len() < 5 + len {
        return Ok(None);
    }
    let kind = buf[0];
    let body = buf[5..5 + len].to_vec();
    buf.drain(..5 + len);
    Ok(Some((kind, body)))
}

/// A plaintext record, split if `body` is longer than one fragment.
pub fn plain(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 5);
    for fragment in body.chunks(PLAINTEXT_MAX) {
        out.push(kind);
        out.extend_from_slice(&VERSION.to_be_bytes());
        out.extend_from_slice(&(fragment.len() as u16).to_be_bytes());
        out.extend_from_slice(fragment);
    }
    out
}

/// The record protection of one direction.
pub struct Direction {
    pub suite: u16,
    pub key: [u8; 32],
    /// ChaCha20 uses all twelve bytes, XORed with the sequence number;
    /// AES-GCM uses the first four as the salt in front of the explicit
    /// nonce.
    pub iv: [u8; 12],
    pub seq: u64,
}

impl Drop for Direction {
    fn drop(&mut self) {
        crate::crypto::wipe::wipe(&mut self.key);
        crate::crypto::wipe::wipe(&mut self.iv);
    }
}
