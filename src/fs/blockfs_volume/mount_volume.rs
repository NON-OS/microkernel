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

//! `mount_volume`: fetches the volume key from the keyring by id, mounts
//! BlockFS with it and installs the state under one write hold. The bytes
//! the keyring answered and the key on the stack are wiped on every way
//! out; the installed state holds its own copy.

use super::error::VolumeError;
use key_to_array::key_to_array;

#[path = "key_to_array.rs"]
mod key_to_array;
use super::state::{VolumeState, VOLUME};
use crate::crypto::constant_time::secure_zero;
use crate::fs::blockfs;
use crate::security::keyring_capsule::retrieve;

pub fn mount_volume(key_id: u32) -> Result<(), VolumeError> {
    let mut key = [0u8; 32];
    mount_in(&mut key, key_id)
}

/// The mount in `key`, the caller's buffer, wiped before this returns.
pub(super) fn mount_in(key: &mut [u8; 32], key_id: u32) -> Result<(), VolumeError> {
    let done = fetch_and_mount(key, key_id);
    secure_zero(key);
    done
}

fn fetch_and_mount(key: &mut [u8; 32], key_id: u32) -> Result<(), VolumeError> {
    let mut bytes = retrieve(key_id).map_err(VolumeError::Keyring)?;
    let taken = key_to_array(&bytes, key);
    // Every byte the answer's buffer holds, to its capacity.
    bytes.resize(bytes.capacity(), 0);
    secure_zero(&mut bytes);
    taken?;
    // The round trip of the keyring is done; the mount and the install are one hold.
    let mut v = VOLUME.write();
    let mount = blockfs::mount(key).map_err(VolumeError::BlockFs)?;
    *v = Some(VolumeState { key: *key, mount });
    Ok(())
}
