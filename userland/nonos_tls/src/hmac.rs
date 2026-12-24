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

//! HMAC over SHA-256 or SHA-384, the hash of the connection's suite, over a
//! message given in parts, computed in the caller.

use hmac::{Hmac, Mac};
use sha2::{Sha256, Sha384};

use super::digest::{Digest, Hash};

/*
 * The message comes in parts so HKDF can feed previous block, info and counter
 * without first gluing them into a fresh buffer. `None` only if the MAC refuses
 * the key, which HMAC does for no length: a long key is hashed first.
 */
/// The tag over the concatenation of `parts`, keyed with `key`.
pub fn tag(hash: Hash, key: &[u8], parts: &[&[u8]]) -> Option<Digest> {
    let mut out = Digest::zero(hash);
    tag_into(hash, key, parts, out.bytes_mut()).then_some(out)
}

/// The tag written into `out`, which is the hash's length, where the caller
/// keeps it; the finalised copy the MAC hands back is wiped. The MAC's own
/// keyed state is the `hmac` crate's, which this version cannot zero.
pub fn tag_into(hash: Hash, key: &[u8], parts: &[&[u8]], out: &mut [u8]) -> bool {
    if out.len() != hash.out_len() {
        return false;
    }
    match hash {
        Hash::Sha256 => {
            let Some(mac) = keyed::<Hmac<Sha256>>(key, parts) else { return false };
            let mut bytes = mac.finalize().into_bytes();
            out.copy_from_slice(&bytes);
            super::traffic_keys::wipe(&mut bytes);
        }
        Hash::Sha384 => {
            let Some(mac) = keyed::<Hmac<Sha384>>(key, parts) else { return false };
            let mut bytes = mac.finalize().into_bytes();
            out.copy_from_slice(&bytes);
            super::traffic_keys::wipe(&mut bytes);
        }
    }
    true
}

/// Whether `expected` is the tag over `parts`, compared in constant time.
pub fn verify(hash: Hash, key: &[u8], parts: &[&[u8]], expected: &[u8]) -> bool {
    match hash {
        Hash::Sha256 => {
            keyed::<Hmac<Sha256>>(key, parts).is_some_and(|m| m.verify_slice(expected).is_ok())
        }
        Hash::Sha384 => {
            keyed::<Hmac<Sha384>>(key, parts).is_some_and(|m| m.verify_slice(expected).is_ok())
        }
    }
}

fn keyed<M: Mac + hmac::digest::KeyInit>(key: &[u8], parts: &[&[u8]]) -> Option<M> {
    let mut mac = <M as Mac>::new_from_slice(key).ok()?;
    for part in parts {
        mac.update(part);
    }
    Some(mac)
}
