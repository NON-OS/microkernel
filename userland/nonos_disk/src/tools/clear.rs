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
//! every copy, so a list of an earlier install names no bundle from then
//! on, and a dropped write of it is found before any body byte.

use super::error::ToolsError;
use crate::sink::{BlockSink, SECTOR_SIZE};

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
