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

//! The trusted developer keys as kept on disk: a fixed magic, then each key
//! as its 32 bytes, at most `KEYS_MAX`. Anything else is refused whole, so a
//! damaged file never trusts a key the person did not choose.

extern crate alloc;

use alloc::vec::Vec;

pub const KEYS_MAGIC: &[u8; 8] = b"NMKTRST1";
pub const KEYS_MAX: usize = 16;
/// The longest well formed file.
pub const KEYS_FILE_MAX: usize = 8 + 32 * KEYS_MAX;

/// Why a keys file was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeysRefused {
    /// It does not start with `KEYS_MAGIC`.
    Magic,
    /// It is shorter than the magic, not whole keys, or past `KEYS_MAX`.
    Length,
    /// It names a key twice.
    Repeated,
}

/// The file for `keys`; past `KEYS_MAX` the rest are left out.
pub fn encode_keys(keys: &[[u8; 32]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(KEYS_FILE_MAX);
    out.extend_from_slice(KEYS_MAGIC);
    keys.iter().take(KEYS_MAX).for_each(|k| out.extend_from_slice(k));
    out
}

pub fn decode_keys(raw: &[u8]) -> Result<Vec<[u8; 32]>, KeysRefused> {
    if raw.len() < KEYS_MAGIC.len() {
        return Err(KeysRefused::Length);
    }
    let body = raw.strip_prefix(KEYS_MAGIC.as_slice()).ok_or(KeysRefused::Magic)?;
    let chunks = body.chunks_exact(32);
    if !chunks.remainder().is_empty() || chunks.len() > KEYS_MAX {
        return Err(KeysRefused::Length);
    }
    let mut keys: Vec<[u8; 32]> = Vec::with_capacity(chunks.len());
    for chunk in chunks {
        let key = <[u8; 32]>::try_from(chunk).map_err(|_| KeysRefused::Length)?;
        if keys.contains(&key) {
            return Err(KeysRefused::Repeated);
        }
        keys.push(key);
    }
    Ok(keys)
}
