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

//! The data drives' rights (block_device/data_drive): one per role, so the
//! vfs reads the packages drive and engine.tide the models drive, and
//! those of neither the other.

use crate::capabilities::{Capability, CapabilityToken};

/// The right that reads the drive of `role` (1 packages, 2 models).
const fn drive_right(role: u8) -> Option<Capability> {
    match role {
        1 => Some(Capability::DrivePackages),
        2 => Some(Capability::DriveModels),
        _ => None,
    }
}

impl CapabilityToken {
    /// The right of Either drive: the gate of the call, before the role is read.
    #[inline]
    pub fn can_drive_read(&self) -> bool {
        (self.grants(Capability::DrivePackages) || self.grants(Capability::DriveModels)) && self.is_valid()
    }
    /// The gate of MkDriveProof: the packages drive right, or a loader
    /// (ForeignExec), which proves bytes it holds and reads nothing of the
    /// drive.
    #[inline]
    pub fn can_drive_proof(&self) -> bool {
        (self.grants(Capability::DrivePackages) || self.grants(Capability::ForeignExec)) && self.is_valid()
    }
    /// The right to read the drive of `role`.
    #[inline]
    pub fn can_drive_role(&self, role: u8) -> bool {
        drive_right(role).is_some_and(|c| self.grants(c)) && self.is_valid()
    }
}
