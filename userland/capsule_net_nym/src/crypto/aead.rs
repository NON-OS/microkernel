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

//! `seal`: ChaCha20-Poly1305 through the `encrypt_into` call (algorithm 0), refusing an
//! output buffer shorter than plaintext plus `TAG_BYTES`.

use nonos_libc::encrypt_into;

use super::types::{CryptoError, Key, Nonce, TAG_BYTES};

const ALGO_CHACHA20_POLY1305: u64 = 0;

pub fn seal(
    key: &Key,
    nonce: &Nonce,
    plaintext: &[u8],
    out: &mut [u8],
) -> Result<usize, CryptoError> {
    if out.len() < plaintext.len() + TAG_BYTES {
        return Err(CryptoError::OutputSmall);
    }
    let n = encrypt_into(ALGO_CHACHA20_POLY1305, &key, &nonce, &plaintext, &mut out[..]);
    if n >= 0 {
        Ok(n as usize)
    } else {
        Err(CryptoError::Seal)
    }
}
