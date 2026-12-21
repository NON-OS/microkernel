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

//! Running a removal: each run written as zeros in its order, then a flush.

use super::error::RemoveError;
use super::plan::removal;
use crate::sink::{BlockSink, SECTOR_SIZE};

/// What a finished removal wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Removed {
    pub sectors_cleared: u64,
}

/// Remove NØNOS from `disk`: refused with nothing written unless its table
/// is the installer's own, and flushed before it returns.
pub fn remove(disk: &mut dyn BlockSink) -> Result<Removed, RemoveError> {
    let plan = removal(disk)?;
    for &(lba, count) in &plan.runs {
        let zeros = alloc::vec![0u8; count as usize * SECTOR_SIZE];
        disk.write_at(lba, &zeros)?;
    }
    disk.flush()?;
    Ok(Removed { sectors_cleared: plan.sectors() })
}
