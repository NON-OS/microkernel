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

//! The open volume, behind a plain lock in place of the trip lock.

use std::sync::{RwLock, RwLockReadGuard};

use crate::fs::blockfs::BlockFsMount;

pub struct VolumeState {
    pub key: [u8; 32],
    pub mount: BlockFsMount,
}

pub struct Volume(RwLock<Option<VolumeState>>);

pub static VOLUME: Volume = Volume(RwLock::new(None));

impl Volume {
    pub fn read(&self) -> RwLockReadGuard<'_, Option<VolumeState>> {
        self.0.read().unwrap_or_else(|e| e.into_inner())
    }

    /// The volume as a boot opens it.
    pub fn open(&self, key: [u8; 32], mount: BlockFsMount) {
        *self.0.write().unwrap_or_else(|e| e.into_inner()) = Some(VolumeState { key, mount });
    }
}
