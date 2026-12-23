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

//! Saving the words under a password, and opening them again.

use alloc::vec::Vec;

use nonos_lock::argon2::{argon2, Argon2Error, Inputs, Params};
use nonos_lock::wipe::secure_zero;

use crate::format::{Header, Refused, FINGERPRINT_LEN, HEADER_LEN, MAX_WORDS_LEN, SALT_LEN};
use crate::normal::normal;

/// The cost a save uses: RFC 9106's memory of 64 MiB in one lane, so it
/// runs on one core, with the most passes the Argon2 takes.
pub const PARAMS: Params = Params { m_kib: 64 * 1024, t: 16, p: 1 };
/// This use of the password, named in the Argon2 associated data, so the
/// key is this file's and no other derivation's.
pub const DOMAIN: &[u8] = b"NONOS wallet backup v1 key";
/// One nonce: every file has a key of its own.
const NONCE: [u8; nonos_seal::NONCE_LEN] = [0; nonos_seal::NONCE_LEN];

/// The key of a file with `salt` and `params`, for `password`.
pub fn key(
    password: &[u8],
    salt: &[u8; SALT_LEN],
    params: Params,
    between: &mut dyn FnMut(),
) -> Result<[u8; 32], Argon2Error> {
    let inputs = Inputs { password, salt, secret: &[], ad: DOMAIN, y: 2 };
    let mut key = [0u8; 32];
    if let Err(e) = argon2(&inputs, params, &mut key, between) {
        secure_zero(&mut key);
        return Err(e);
    }
    Ok(key)
}

/// The file holding `words`, under `password`, with the fresh `salt` and
/// the wallet's `fingerprint`, saved on `day`. None when the words are too
/// long or the password holds a character none is taken of.
pub fn seal(
    words: &[u8],
    password: &[u8],
    salt: &[u8; SALT_LEN],
    (fingerprint, day): (&[u8; FINGERPRINT_LEN], u32),
    params: Params,
    between: &mut dyn FnMut(),
) -> Option<Vec<u8>> {
    if words.len() > MAX_WORDS_LEN {
        return None;
    }
    let header =
        Header { params, salt: *salt, fingerprint: *fingerprint, day, len: words.len() as u16 };
    let head = header.bytes();
    let password = normal(password)?;
    let mut key = key(password.bytes(), salt, params, between).ok()?;
    let mut file = Vec::new();
    file.try_reserve_exact(HEADER_LEN + words.len() + nonos_seal::TAG_LEN).ok()?;
    file.extend_from_slice(&head);
    file.resize(HEADER_LEN + words.len() + nonos_seal::TAG_LEN, 0);
    let sealed = nonos_seal::seal(&key, &NONCE, &head, words, &mut file[HEADER_LEN..]);
    secure_zero(&mut key);
    sealed.ok().map(|_| file)
}

/// The words in `file`, written to `out`; their length. Bounds and lengths
/// are checked before the key is derived; the key is wiped before return.
pub fn open(
    file: &[u8],
    password: &[u8],
    out: &mut [u8],
    between: &mut dyn FnMut(),
) -> Result<usize, Refused> {
    let header = Header::parse(file)?;
    if out.len() < usize::from(header.len) {
        return Err(Refused::Damaged);
    }
    /* No save takes such a character, so it cannot be the password. */
    let password = normal(password).ok_or(Refused::Locked)?;
    let mut key = key(password.bytes(), &header.salt, header.params, between)
        .map_err(|_| Refused::Damaged)?;
    let opened = open_keyed(file, &key, out);
    secure_zero(&mut key);
    opened
}

/// The words of `file`, already parsed, under `key`; `out` is wiped on a
/// refusal.
pub fn open_keyed(file: &[u8], key: &[u8; 32], out: &mut [u8]) -> Result<usize, Refused> {
    let opened = nonos_seal::open(key, &NONCE, &file[..HEADER_LEN], &file[HEADER_LEN..], out);
    match opened {
        Ok(n) => Ok(n),
        Err(_) => {
            secure_zero(out);
            Err(Refused::Locked)
        }
    }
}
