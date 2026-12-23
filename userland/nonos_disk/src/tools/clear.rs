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

//! The first sector of a list zeroed, flushed and read back: the start of
//! every copy, and the whole of the clear an update makes when it copies
//! no region over a tools partition, so no list of an earlier release is
//! served with the kernel it writes (adr/0024, update).

use nonos_toolchain_bundle::LIST_LEN;

use super::error::ToolsError;
use crate::layout::Extent;
use crate::sink::{BlockSink, SECTOR_SIZE};

// Refused before any write when the partition cannot hold a list. A
// clear that failed is sent once more, as a copy unlists: best effort, so
// a disk with one bad moment is left with no list either.
pub(crate) fn clear_list(sink: &mut dyn BlockSink, tools: Extent) -> Result<(), ToolsError> {
    let bytes = tools.sectors.checked_mul(SECTOR_SIZE as u64).ok_or(ToolsError::Overflow)?;
    if bytes < LIST_LEN as u64 {
        return Err(ToolsError::Outside { offset: 0 });
    }
    let cleared = zero_head(sink, tools.first);
    if cleared.is_err() && sink.write_at(tools.first, &[0u8; SECTOR_SIZE]).is_ok() {
        let _ = sink.flush();
    }
    cleared
}

pub(super) fn zero_head(sink: &mut dyn BlockSink, lba: u64) -> Result<(), ToolsError> {
    sink.write_at(lba, &[0u8; SECTOR_SIZE])?;
    sink.flush()?;
    let mut got = [0u8; SECTOR_SIZE];
    sink.read_at(lba, &mut got)?;
    if got.iter().any(|&b| b != 0) {
        return Err(ToolsError::Mismatch { lba });
    }
    Ok(())
}
