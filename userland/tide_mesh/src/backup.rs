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

//! A backup a machine keeps on its pair, sealed before it leaves under a
//! key the peer never holds, so the peer keeps bytes it cannot read and
//! cannot change unseen. A backup is its turn (eight bytes, little-endian),
//! its nonce, then ChaCha20-Poly1305 of the bytes, bound to the name and
//! the turn. The nonce is an HMAC-SHA-512 of the name, the turn and the
//! bytes, so two different backups never share a nonce, even when a
//! machine that lost its disk counts its turns from the start again. The
//! two keys are HKDF-SHA-512 of the key the machine hands in.

use alloc::vec;
use alloc::vec::Vec;

use nonos_hash::{hkdf512_expand, hkdf512_extract, wipe, HmacSha512};
use nonos_seal::{open, seal, NONCE_LEN, TAG_LEN};

use crate::MeshError;

/// The longest name of a backup.
pub const NAME: usize = 64;

const DOMAIN: &[u8] = b"tide mesh backup";
const HEAD: usize = 8 + NONCE_LEN;

/// `bytes` sealed as the backup `name` of the turn `turn`.
pub fn seal_backup(
    key: &[u8; 32],
    name: &[u8],
    turn: u64,
    bytes: &[u8],
) -> Result<Vec<u8>, MeshError> {
    let bound = bound(name, turn)?;
    let (mut sealing, mut nonces) = keys(key)?;
    let mut mac = HmacSha512::new(&nonces);
    mac.update(&bound);
    mac.update(bytes);
    let mut nonce = [0u8; NONCE_LEN];
    nonce.copy_from_slice(&mac.finalize()[..NONCE_LEN]);
    let mut out = vec![0u8; HEAD + bytes.len() + TAG_LEN];
    out[..8].copy_from_slice(&turn.to_le_bytes());
    out[8..HEAD].copy_from_slice(&nonce);
    let sealed = seal(&sealing, &nonce, &bound, bytes, &mut out[HEAD..]);
    wipe(&mut sealing);
    wipe(&mut nonces);
    sealed.map_err(|_| MeshError::Damaged)?;
    Ok(out)
}

/// The turn and the bytes of the backup `name` the peer gave back, if it
/// opens and is of the turn `least` or a later one.
pub fn open_backup(
    key: &[u8; 32],
    name: &[u8],
    least: u64,
    backup: &[u8],
) -> Result<(u64, Vec<u8>), MeshError> {
    if backup.is_empty() {
        return Err(MeshError::Absent);
    }
    let (turn, rest) = backup.split_first_chunk::<8>().ok_or(MeshError::Damaged)?;
    let (nonce, sealed) = rest.split_first_chunk::<NONCE_LEN>().ok_or(MeshError::Damaged)?;
    let turn = u64::from_le_bytes(*turn);
    let bound = bound(name, turn)?;
    let (mut sealing, mut nonces) = keys(key)?;
    let mut out = vec![0u8; sealed.len().saturating_sub(TAG_LEN)];
    let opened = open(&sealing, nonce, &bound, sealed, &mut out);
    wipe(&mut sealing);
    wipe(&mut nonces);
    opened.map_err(|_| MeshError::Damaged)?;
    match turn < least {
        true => Err(MeshError::Stale),
        false => Ok((turn, out)),
    }
}

/// A name of one to `NAME` bytes, with its length first.
pub(crate) fn named(name: &[u8]) -> Result<Vec<u8>, MeshError> {
    match name.len() {
        1..=NAME => Ok([&[name.len() as u8][..], name].concat()),
        _ => Err(MeshError::Damaged),
    }
}

fn bound(name: &[u8], turn: u64) -> Result<Vec<u8>, MeshError> {
    Ok([DOMAIN, &named(name)?, &turn.to_le_bytes()].concat())
}

fn keys(key: &[u8; 32]) -> Result<([u8; 32], [u8; 64]), MeshError> {
    let mut prk = hkdf512_extract(DOMAIN, key);
    let (mut sealing, mut nonces) = ([0u8; 32], [0u8; 64]);
    let made = hkdf512_expand(&prk, b"seal", &mut sealing)
        .and_then(|()| hkdf512_expand(&prk, b"nonce", &mut nonces));
    wipe(&mut prk);
    made.map_err(|_| MeshError::Damaged)?;
    Ok((sealing, nonces))
}
