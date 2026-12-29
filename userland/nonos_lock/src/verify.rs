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

//! Making a verifier from a passphrase and checking a passphrase against
//! one. The tag is compared in constant time and every derived copy is
//! wiped before it is let go.
//!
//! A keyed record ("NLK2") is made from one Argon2id output of 64 bytes: a
//! single BLAKE2b-512 output (RFC 9106 H' at 64 bytes). Its first half is
//! the tag the record keeps; its second half is the passphrase key, which
//! a right check hands back and nothing writes. The tag gives no way to the
//! key but the passphrase.

use crate::argon2::{argon2id, Argon2Error, Params};
use crate::record::{Record, PARAMS, SALT_LEN, TAG_LEN};
use crate::wipe::{ct_eq, secure_zero};

/// The passphrase key of a keyed record: the second half of its output.
/// Wiped when dropped.
pub struct PassKey(pub [u8; 32]);

impl Drop for PassKey {
    fn drop(&mut self) {
        secure_zero(&mut self.0);
    }
}

/// What a check found.
pub enum Opened {
    /// Not the passphrase.
    Wrong,
    /// The passphrase of a record of "NLK1": it has no key, and is to be
    /// made again keyed (`make`).
    Unkeyed,
    /// The passphrase, and the key of its keyed record.
    Keyed(PassKey),
}

/// The tag and the key of `passphrase` under `salt`: one 64-byte output.
pub fn derive_keyed(
    passphrase: &[u8],
    salt: &[u8; SALT_LEN],
    params: Params,
    between: &mut dyn FnMut(),
) -> Result<([u8; TAG_LEN], PassKey), Argon2Error> {
    let mut out = [0u8; 2 * TAG_LEN];
    let done = argon2id(passphrase, salt, params, &mut out, between);
    let mut tag = [0u8; TAG_LEN];
    let mut key = PassKey([0u8; 32]);
    tag.copy_from_slice(&out[..TAG_LEN]);
    key.0.copy_from_slice(&out[TAG_LEN..]);
    secure_zero(&mut out);
    match done {
        Ok(()) => Ok((tag, key)),
        Err(e) => {
            secure_zero(&mut tag);
            Err(e)
        }
    }
}

/// Argon2id of `passphrase` under `salt`, 32 bytes. `between` runs after
/// each segment, so a long derivation can yield.
pub fn derive(
    passphrase: &[u8],
    salt: &[u8; SALT_LEN],
    params: Params,
    between: &mut dyn FnMut(),
) -> Result<[u8; TAG_LEN], Argon2Error> {
    let mut tag = [0u8; TAG_LEN];
    match argon2id(passphrase, salt, params, &mut tag, between) {
        Ok(()) => Ok(tag),
        Err(e) => {
            secure_zero(&mut tag);
            Err(e)
        }
    }
}

/// A new keyed record for `passphrase` under the fresh `salt`, at `PARAMS`,
/// with no wrong entries, and its key.
pub fn make(
    passphrase: &[u8],
    salt: &[u8; SALT_LEN],
    between: &mut dyn FnMut(),
) -> Result<(Record, PassKey), Argon2Error> {
    let (tag, key) = derive_keyed(passphrase, salt, PARAMS, between)?;
    Ok((Record { keyed: true, params: PARAMS, salt: *salt, tag, failures: 0 }, key))
}

/// Whether `passphrase` is the one `record` was made from.
pub fn matches(
    record: &Record,
    passphrase: &[u8],
    between: &mut dyn FnMut(),
) -> Result<bool, Argon2Error> {
    Ok(!matches!(open(record, passphrase, between)?, Opened::Wrong))
}

/// `passphrase` checked against `record`, and the key of a keyed one.
pub fn open(
    record: &Record,
    passphrase: &[u8],
    between: &mut dyn FnMut(),
) -> Result<Opened, Argon2Error> {
    if !record.keyed {
        let mut tag = derive(passphrase, &record.salt, record.params, between)?;
        let same = ct_eq(&tag, &record.tag);
        secure_zero(&mut tag);
        return Ok(if same { Opened::Unkeyed } else { Opened::Wrong });
    }
    let (mut tag, key) = derive_keyed(passphrase, &record.salt, record.params, between)?;
    let same = ct_eq(&tag, &record.tag);
    secure_zero(&mut tag);
    Ok(if same { Opened::Keyed(key) } else { Opened::Wrong })
}
