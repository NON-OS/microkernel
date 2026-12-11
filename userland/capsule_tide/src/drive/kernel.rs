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
//! The models drive as the kernel lends it: MkDriveRead of role 2, whole
//! sectors, at most 32 KiB a call. The kernel checks nothing of the bytes
//! those of but the header, which it answers from the copy it verified; the
//! reader checks every chunk. The errno of the last refusal is kept, so the
//! engine can say why the drive went unused.

use core::sync::atomic::{AtomicI64, Ordering};

use nonos_libc::mk_drive_read;
use nonos_pkg_drive::reader::Sectors;
use nonos_pkg_drive::Error;

/// The models drive role.
const MODELS: u64 = 2;

/// The errno of the last read the kernel refused, 0 for none.
static REFUSED: AtomicI64 = AtomicI64::new(0);

pub struct Kernel;

/// The errno of the last read the kernel refused: ENODEV with no models
/// drive, EPERM without the DriveModels right.
pub fn refused() -> i64 {
    REFUSED.load(Ordering::Relaxed)
}

impl Sectors for Kernel {
    const MAX_BYTES: usize = 32 * 1024;

    fn read(&self, lba: u64, out: &mut [u8]) -> Result<(), Error> {
        let got = mk_drive_read(MODELS, lba, out);
        if got == out.len() as i64 {
            return Ok(());
        }
        REFUSED
            .store(if got < 0 { -got } else { i64::from(tide_abi::errno::EIO) }, Ordering::Relaxed);
        // The refusal of the device, not a check of the bytes: `refused` says which.
        Err(Error::Range)
    }
}
