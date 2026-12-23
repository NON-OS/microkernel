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

//! A tools copy driven to its end over a stick and a target, as an
//! installer drives it, with the partition this suite writes into.

use nonos_disk::{ToolsCopy, ToolsError, ToolsPlan, ToolsProgress, ToolsSource, SECTOR_SIZE};

use super::tools_target::Target;

/// The first sector of the partition, and its length: 8 MiB.
pub const FIRST: u64 = 2048;
pub const SECTORS: u64 = 16_384;

pub fn partition_bytes() -> u64 {
    SECTORS * SECTOR_SIZE as u64
}

/// The copy of what `stick` lists into a target of `FIRST + SECTORS`.
pub fn copy(stick: &mut dyn ToolsSource, target: &mut Target) -> Result<(u64, u64), ToolsError> {
    let plan = ToolsPlan::read(stick, partition_bytes())?.expect("the stick lists bundles");
    let mut copy = ToolsCopy::new(plan, FIRST, SECTORS)?;
    let mut last = (0, 0);
    for _ in 0..100_000 {
        match copy.step(stick, target)? {
            ToolsProgress::Copying { done, total } => last = (done, total),
            ToolsProgress::Done => return Ok(last),
        }
    }
    panic!("the copy never ended")
}
