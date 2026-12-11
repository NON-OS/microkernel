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
//! backends the NONOS disk is chosen from, kept one per role, and read,
//! never written: this module has no write path, and the NONOS disk
//! selection passes a data drive over (select.rs), so no store or plan
//! write can reach one.

pub(crate) mod rule;

use core::sync::atomic::{AtomicU64, Ordering};

use spin::Mutex;

use super::backend::Backend;
use super::capacity::capacity_on;
use super::order::order;
use super::read::{head, read_on};
use super::BlockDeviceError;
use rule::{bound, role_of, Drives, Offer, Shape, MAGIC};

static DRIVES: Mutex<Drives<Backend>> = Mutex::new(Drives::new());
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

/// Read `out.len()` bytes from sector `lba` of the drive of `role`.
pub fn read_drive(role: u8, lba: u64, out: &mut [u8]) -> Result<(), DriveError> {
    let (disk, sectors) = drive(role).ok_or(DriveError::NoDrive)?;
    bound(lba, out.len() as u64, sectors).map_err(DriveError::Shape)?;
    read_on(disk, lba, out).map_err(DriveError::Disk)
}

fn drive(role: u8) -> Option<(Backend, u64)> {
    if let Some(d) = DRIVES.lock().get(role) {
        return Some(d);
    }
    let now = crate::time::timestamp_millis();
    let last = LAST_PASS_MS.load(Ordering::Acquire);
    if last != 0 && now.saturating_sub(last) < PASS_EVERY_MS {
        return None;
    }
    LAST_PASS_MS.store(now.max(1), Ordering::Release);
    pass();
    DRIVES.lock().get(role)
}

/// Ask every backend but the NONOS disk sector 0, and keep each drive.
fn pass() {
    let nonos = super::kept::chosen();
    let mut sector = [0u8; 512];
    for b in order() {
        if Some(b) == nonos || read_on(b, 0, &mut sector).is_err() {
            continue;
        }
        let Some(role) = role_of(&sector) else { continue };
        let Ok(sectors) = capacity_on(b) else { continue };
        let offer = DRIVES.lock().offer(role, b, sectors, nonos);
        match offer {
            Offer::Kept => crate::log::info!("[DRIVE] role {} on {}: {} sectors, read-only", role, b.shown(), sectors),
            Offer::Duplicate => crate::log::warn!("[DRIVE] role {} on {} refused: the role has a drive", role, b.shown()),
            Offer::Again | Offer::NonosDisk => {}
        }
    }
}
