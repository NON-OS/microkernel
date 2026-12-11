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

//! The models drive on a release image, where capsule_tide lacks
//! DriveModels (CAPSULE_DEV_OPTIONAL_CAPS): the kernel refuses every read
//! with EPERM, which capsule_tide/src/drive/kernel.rs turns into Range, so
//! finding the drive is an error, never a drive, and
//! capsule_tide/src/drive/said.rs answers None for every error: the model
//! is read directly or through the volume.

use crate::drive_model::ModelDrive;
use nonos_pkg_drive::reader::Sectors;
use nonos_pkg_drive::Error;

/// The kernel without the right: every read refused, as kernel.rs says it.
struct Refused;

impl Sectors for Refused {
    const MAX_BYTES: usize = 32 * 1024;

    fn read(&self, _lba: u64, _out: &mut [u8]) -> Result<(), Error> {
        Err(Error::Range)
    }
}

#[test]
fn without_drive_models_the_drive_is_not_found_and_nothing_is_read() {
    let pinned = [(1_000u64, [7u8; 32])];
    assert!(ModelDrive::find(Refused, &pinned).is_err());
}
