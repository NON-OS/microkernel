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

//! Parser table getters: stats, table presence and address by signature,
//! and `with_data` for a closure over the parsed `AcpiData`.

use super::state::{STATS, TABLES};
use crate::arch::x86_64::acpi::data::{AcpiData, AcpiStats};

pub fn stats() -> AcpiStats {
    *STATS.read()
}

pub fn has_table(signature: &[u8; 4]) -> bool {
    let sig = u32::from_le_bytes(*signature);
    TABLES.read().as_ref().map(|t| t.tables.contains_key(&sig)).unwrap_or(false)
}

pub fn table_address(signature: &[u8; 4]) -> Option<u64> {
    let sig = u32::from_le_bytes(*signature);
    TABLES.read().as_ref().and_then(|t| t.tables.get(&sig).copied())
}

pub fn with_data<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&AcpiData) -> R,
{
    TABLES.read().as_ref().map(|t| f(&t.data))
}

/// `with_data` that never waits: `None` while the lock is held for writing,
/// for a path that may not block (the panic path soft-off read).
pub fn try_with_data<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&AcpiData) -> R,
{
    TABLES.try_read()?.as_ref().map(|t| f(&t.data))
}
