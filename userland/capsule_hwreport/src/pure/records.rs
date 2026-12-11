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

//! MkAcpiMeasured bytes as the records the report takes, 44 bytes each.

use nonos_hwreport::acpi::RECORD_LEN;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ragged(pub usize);

/// Every record, or Ragged with the length when it is not a whole number of
/// records: a kernel answer this capsule does not read.
pub fn records(b: &[u8]) -> Result<core::slice::ChunksExact<'_, u8>, Ragged> {
    if !b.len().is_multiple_of(RECORD_LEN) {
        return Err(Ragged(b.len()));
    }
    Ok(b.chunks_exact(RECORD_LEN))
}
