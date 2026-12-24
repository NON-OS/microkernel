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

//! Which disk the block layer reads and writes: the one NONOS lives on.
//!
//! A machine may carry the boot disk of the firmware on AHCI next to the data disk
//! on NVMe, or the stick of an installer next to the disk it installed, so each
//! driver the boot disk may lie behind is asked in turn (boot_loop.rs). The disk
//! whose table holds the partition of the loader is kept, with none named the
//! first NONOS disk, and another only once every driver answered and settle.rs
//! allows it. Nothing is kept while a driver that may hold it cannot say.

use super::backend::Backend;
use super::boot_loop::{walk, Outcome};
use super::kept::{chosen, keep};
use super::settle::settle;
use super::BlockDeviceError;

pub fn selected() -> Result<Backend, BlockDeviceError> {
    if let Some(b) = chosen() {
        return Ok(b);
    }
    match walk() {
        Outcome::Match((b, places, tools)) => Ok(keep(b, places, tools)),
        // A dead disk to every caller, so the data volume is held in RAM.
        Outcome::Pending(refused) => Err(refused.unwrap_or(BlockDeviceError::Dead)),
        Outcome::Off => Err(BlockDeviceError::Dead),
        Outcome::Caller(e) => Err(e),
        // Every driver answered: no wait is left for settle.rs to start.
        Outcome::NoBootDisk(other) => settle(other, None),
    }
}
