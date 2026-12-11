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

//! /pkg: the package drive, mounted read-only (docs/userland/package-drive).
//! The kernel keeps a drive only once its header verifies against the
//! release anchor, and answers reads of the header from that verified copy;
//! every other chunk is checked here against the tree before it is used or
//! cached. Without a drive, or without the DrivePackages right, /pkg is
//! absent and nothing else changes.

mod attach;
mod device;
mod ops;

use core::cell::RefCell;

use nonos_pkg_drive::mount::Mount;

use device::DriveSectors;

/// Where the drive appears.
pub const ROOT: &str = "/pkg";
/// /pkg handles are numbered from here, apart from the store.
pub const FD_BASE: u32 = 0x4000_0000;
/// Checked chunks kept for reads: 32 MiB of the hottest files of the drive.
pub const CACHE_BYTES: usize = 32 << 20;

/// The path inside the drive for a path under /pkg ("" for /pkg itself).
pub fn rel(path: &str) -> Option<&str> {
    match path.strip_prefix(ROOT) {
        Some("") => Some(""),
        Some(rest) => rest.strip_prefix('/'),
        None => None,
    }
}

pub fn is_pkg_fd(fd: u32) -> bool {
    fd >= FD_BASE
}

/// The mount, attached on first use. A RefCell, since stat and list answer
/// through the shared borrow of the store; the vfs serves one request at a time.
#[derive(Default)]
pub struct Pkg {
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    mount: Option<Mount<DriveSectors>>,
    tried_ms: Option<u64>,
}
