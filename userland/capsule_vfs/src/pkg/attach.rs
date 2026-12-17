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

//! The drive mounted the first time /pkg is asked for and a drive answers,
//! tried again at most once a second while none does.

use alloc::vec;

use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::mount::Mount;
use nonos_pkg_drive::reader::{Drive, Sectors};
use nonos_pkg_drive::Header;

use super::device::{DriveSectors, DRIVE_PACKAGES};
use super::{State, CACHE_BYTES};

const RETRY_MS: u64 = 1000;

impl State {
    /// The mount, attaching it if it is not yet and the last try was over a
    /// second ago; None while no drive with a good tree answers.
    pub(super) fn mounted(&mut self) -> Option<&mut Mount<DriveSectors>> {
        if self.mount.is_none() {
            let now = now_ms();
            if self.tried_ms.is_some_and(|t| now.saturating_sub(t) < RETRY_MS) {
                return None;
            }
            self.tried_ms = Some(now);
            self.mount = attach();
        }
        self.mount.as_mut()
    }
}

fn attach() -> Option<Mount<DriveSectors>> {
    // Only a development seal puts DrivePackages in the vfs manifest, and a
    // call outside the manifest ends the capsule: asked first, no /pkg without.
    if !nonos_libc::mk_cap_check(nonos_libc::mk_getpid(), DRIVE_PACKAGES) {
        return None;
    }
    let mut block = vec![0u8; HEADER_BYTES];
    DriveSectors.read(0, &mut block).ok()?;
    let header = Header::parse(&block).ok()?;
    let capacity = header.image_bytes.div_ceil(4096) * 4096;
    let drive = Drive::from_kept_header(DriveSectors, capacity, &block, CACHE_BYTES).ok()?;
    Some(Mount::new(drive))
}

fn now_ms() -> u64 {
    u64::try_from(nonos_libc::mk_time_millis()).unwrap_or(0)
}
