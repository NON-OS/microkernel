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
//! allows it. Nothing is kept while a driver that may hold it cannot say, but
//! the one disk asked that holds the partition the loader named
//! (boot_walk_rule.rs `early`).

use super::backend::Backend;
use super::boot_keep::decide;
use super::boot_loop::{walk, Outcome};
use super::booted::partition;
use super::kept::usable;
use super::settle::settle;
use super::BlockDeviceError;

pub fn selected() -> Result<Backend, BlockDeviceError> {
    if let Some(b) = usable()? {
        return Ok(b);
    }
    match walk() {
        Outcome::Match(l) => decide(l, partition().is_some()),
        // A dead disk to every caller, so the data volume is held in RAM.
        Outcome::Pending(refused) => Err(refused.unwrap_or(BlockDeviceError::Dead)),
        Outcome::Off(_) => Err(BlockDeviceError::Dead),
        Outcome::Caller(e) => Err(e),
        Outcome::NoBootDisk(other) => settle(other),
    }
}
