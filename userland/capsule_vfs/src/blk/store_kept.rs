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

//! The records the disk holds, by name and digest, for the store to set
//! beside the files in memory. Nothing is written.

use alloc::string::String;
use alloc::vec::Vec;

use super::error::BlkError;
use super::store_table::Table;

/// Each record of the table that stood up: its name and the digest of its
/// bytes as it was written.
pub fn records() -> Result<Vec<(String, [u8; 16])>, BlkError> {
    let t = Table::read()?;
    Ok(t.entries.iter().map(|e| (e.name.clone(), e.digest)).collect())
}
