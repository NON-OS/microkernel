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

//! The drive read of the kernel for the host (MkDriveRead,
//! src/syscall/microkernel/drive_read.rs): one package drive image per
//! test thread, served for role 1 alone, whole sectors and at most 32 KiB a
//! read, inside the image; ENODEV with no image or another role, EINVAL off
//! a sector, too long or past the end. Without the drive right (the vfs of
//! a release image, CAPSULE_DEV_OPTIONAL_CAPS) the kernel ends the vfs at
//! its first read, so a read here panics; MkCapCheck says whether it is
//! held. And a wall clock a test sets.

use std::cell::{Cell, RefCell};

const ENODEV: i64 = -19;
const EINVAL: i64 = -22;
const MAX: usize = 32 * 1024;
const DRIVE_PACKAGES: u64 = 1 << 48;

thread_local! {
    static DRIVE: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
    static RIGHT: Cell<bool> = const { Cell::new(true) };
    static WALL_MS: Cell<i64> = const { Cell::new(1_800_000_000_000) };
}

/// The image this thread role-1 drive holds, or none.
pub fn set_drive(image: Option<Vec<u8>>) {
    DRIVE.with(|d| *d.borrow_mut() = image);
}

/// Whether this thread holds the drive right.
pub fn set_drive_right(held: bool) {
    RIGHT.with(|r| r.set(held));
}

/// Changes a byte of the drive of this thread, as a disk changed under a mount.
pub fn flip_drive_byte(at: usize, mask: u8) {
    DRIVE.with(|d| d.borrow_mut().as_mut().map(|img| img[at] ^= mask));
}

pub fn mk_getpid() -> u32 {
    1
}

/// MkCapCheck: DrivePackages as the drive right is set, no other bit.
pub fn mk_cap_check(_pid: u32, mask: u64) -> bool {
    mask == DRIVE_PACKAGES && RIGHT.with(Cell::get)
}

pub fn mk_drive_read(role: u64, lba: u64, buf: &mut [u8]) -> i64 {
    assert!(RIGHT.with(Cell::get), "MkDriveRead without DrivePackages: the kernel ends the vfs");
    if buf.is_empty() || buf.len() % 512 != 0 || buf.len() > MAX {
        return EINVAL;
    }
    DRIVE.with(|d| match (role, d.borrow().as_ref()) {
        (1, Some(img)) => {
            let at = lba as usize * 512;
            match img.get(at..at + buf.len()) {
                Some(src) => {
                    buf.copy_from_slice(src);
                    buf.len() as i64
                }
                None => EINVAL,
            }
        }
        _ => ENODEV,
    })
}

pub fn set_time_ms(t: i64) {
    WALL_MS.with(|w| w.set(t));
}

pub fn mk_time_millis() -> i64 {
    WALL_MS.with(Cell::get)
}
