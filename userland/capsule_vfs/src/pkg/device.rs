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

//! The package drive as the device of the reader: whole sectors through the
//! the drive read of kernel for role 1, at most 32 KiB a read. The kernel
//! answers the sectors of the header from the copy it verified.

use nonos_libc::mk_drive_read;
use nonos_pkg_drive::reader::Sectors;
use nonos_pkg_drive::Error;

/// The packages role, as the drive header and the kernel number it.
pub const ROLE_PACKAGES: u64 = 1;

/// DrivePackages, as abi/caps.toml numbers it.
pub const DRIVE_PACKAGES: u64 = 1 << 48;

pub struct DriveSectors;

impl Sectors for DriveSectors {
    const MAX_BYTES: usize = 32 * 1024;

    fn read(&self, lba: u64, out: &mut [u8]) -> Result<(), Error> {
        let n = mk_drive_read(ROLE_PACKAGES, lba, out);
        if n == out.len() as i64 {
            Ok(())
        } else {
            Err(Error::Device)
        }
    }
}
