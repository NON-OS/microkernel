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

//! Whether a controller just brought up holds the disk NONOS runs from: its
//! namespace read where the store and the plan start (discover/marks.rs).

use alloc::vec;

use crate::discover::marks::{marked, spot, PLAN_BYTE, PLAN_MAGIC, STORE_BYTE, STORE_MAGIC};
use crate::setup::Driver;

/// True when the store or the plan magic is where it starts. A read that
/// fails reads as not carrying NONOS: the disk is still served if nothing
/// better comes up.
pub(super) fn carries_nonos(driver: &mut Driver) -> bool {
    let regs = driver.device.regs;
    let Some(io) = driver.io.as_mut() else { return false };
    let (lba_size, capacity) = (io.lba_size, io.capacity_sectors);
    let mut block = vec![0u8; lba_size as usize];
    [(STORE_BYTE, STORE_MAGIC), (PLAN_BYTE, PLAN_MAGIC)].into_iter().any(|(at, magic)| {
        let Some((lba, off)) = spot(at, lba_size, capacity) else { return false };
        io.read_into(regs, lba, 1, &mut block).is_ok() && marked(&block, off, magic)
    })
}
