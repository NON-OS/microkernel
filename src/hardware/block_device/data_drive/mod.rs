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

//! The data drives of the kernel (rule.rs): found by a pass over the same
//! backends the NONOS disk is chosen from, kept one per role once the
//! header verifies (header_rule.rs, verify.rs), and read,
//! never written: this module has no write path, and the NONOS disk
//! selection passes a data drive over (select.rs), so no store or plan
//! write can reach one.

pub(crate) mod generation;
pub(crate) mod walk;
pub(crate) mod header_rule;
pub(crate) mod rule;
mod pass;
mod verify;

use core::sync::atomic::{AtomicU64, Ordering};

use spin::Mutex;

use super::backend::Backend;
use super::read::{head, read_on};
use super::BlockDeviceError;
use alloc::boxed::Box;
use header_rule::{overlay, HEADER_BYTES};
use rule::{bound, Drives, Shape, MAGIC};

pub(super) static DRIVES: Mutex<Drives<Backend>> = Mutex::new(Drives::new());
/// Each kept the verified header of the drive, by role: reads of its sectors are
/// answered from here.
pub(super) static HEADERS: Mutex<[Option<Box<[u8; HEADER_BYTES]>>; 2]> = Mutex::new([None, None]);
/// When the disk of each role last had its first sector compared with the kept
/// header: a device swapped behind a backend is noticed within a second.
pub(super) static CHECKED_MS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
/// The serial below which no drive is kept. No floor is recorded across
/// boots yet; until one is, every signed serial is admitted.
pub(super) const SERIAL_FLOOR: u64 = 0;
/// When the last pass ran: a role with no drive is looked for again at
/// most once a second, so a reader asking in a loop does not ask every
/// disk each time.
static LAST_PASS_MS: AtomicU64 = AtomicU64::new(0);
const PASS_EVERY_MS: u64 = 1000;

/// Why a data drive read failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveError {
    /// No drive has that role.
    NoDrive,
    Shape(Shape),
    Disk(BlockDeviceError),
}

/// Whether `b` disk is a data drive: the pass of the NONOS disk skips it.
pub(super) fn is_data_drive(b: Backend) -> bool {
    head(b, 0).is_ok_and(|h| &h == MAGIC)
}

/// Read `out.len()` bytes from sector `lba` of the drive of `role`, the
/// the sectors of the header from its verified copy. A drive whose disk fails a
/// read, or whose first sector no longer matches, is dropped.
pub fn read_drive(role: u8, lba: u64, out: &mut [u8]) -> Result<(), DriveError> {
    let (disk, sectors) = drive(role).ok_or(DriveError::NoDrive)?;
    bound(lba, out.len() as u64, sectors).map_err(DriveError::Shape)?;
    let header = HEADERS.lock()[usize::from(role) - 1].clone().ok_or(DriveError::NoDrive)?;
    if !still_there(role, disk, &header) {
        drop_role(role);
        return Err(DriveError::NoDrive);
    }
    if let Err(e) = read_on(disk, lba, out) {
        drop_role(role);
        return Err(DriveError::Disk(e));
    }
    overlay(lba, out, &header);
    Ok(())
}

/// Whether `disk` first sector is still that of the kept header, asked at most
/// once a second.
fn still_there(role: u8, disk: Backend, header: &[u8; HEADER_BYTES]) -> bool {
    let now = crate::time::timestamp_millis();
    let at = &CHECKED_MS[usize::from(role) - 1];
    if now.saturating_sub(at.load(Ordering::Acquire)) < PASS_EVERY_MS {
        return true;
    }
    let mut first = [0u8; 512];
    let same = read_on(disk, 0, &mut first).is_ok() && first[..] == header[..512];
    at.store(now, Ordering::Release);
    same
}

pub(super) fn drop_role(role: u8) {
    DRIVES.lock().forget(role);
    HEADERS.lock()[usize::from(role) - 1] = None;
    generation::bump(role);
    crate::log::warn!("[DRIVE] role {} dropped: its disk failed or changed", role);
}

pub(super) fn drive(role: u8) -> Option<(Backend, u64)> {
    if let Some(d) = DRIVES.lock().get(role) {
        return Some(d);
    }
    let now = crate::time::timestamp_millis();
    let last = LAST_PASS_MS.load(Ordering::Acquire);
    if last != 0 && now.saturating_sub(last) < PASS_EVERY_MS {
        return None;
    }
    LAST_PASS_MS.store(now.max(1), Ordering::Release);
    pass::pass();
    DRIVES.lock().get(role)
}
