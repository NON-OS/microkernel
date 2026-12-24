// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! `format_volume`: draws a random volume key, stores it in the keyring
//! as a master key, formats BlockFS, installs the mount and returns its id.
//! The key on the stack is wiped on every way out; the installed state
//! holds its own copy.

use super::error::VolumeError;
use super::state::{VolumeState, VOLUME};
use crate::crypto::constant_time::secure_zero;
use crate::fs::blockfs;
use crate::security::keyring_capsule::{store, KeyType};

pub fn format_volume(uuid: [u8; 16]) -> Result<u32, VolumeError> {
    let mut key = [0u8; 32];
    format_in(&mut key, uuid)
}

/// The format in `key`, the caller's buffer, wiped before this returns.
pub(super) fn format_in(key: &mut [u8; 32], uuid: [u8; 16]) -> Result<u32, VolumeError> {
    let done = draw_and_format(key, uuid);
    secure_zero(key);
    done
}

fn draw_and_format(key: &mut [u8; 32], uuid: [u8; 16]) -> Result<u32, VolumeError> {
    crate::crypto::rng::fill_random_bytes_secure(key).map_err(|_| VolumeError::NoRandomness)?;
    let key_id = store(KeyType::MasterKey, key, 0).map_err(VolumeError::Keyring)?;
    // The round trip of the keyring is done; the format and the install are one hold.
    let mut v = VOLUME.write();
    let mount = blockfs::format(key, uuid).map_err(VolumeError::BlockFs)?;
    *v = Some(VolumeState { key: *key, mount });
    Ok(key_id)
}
