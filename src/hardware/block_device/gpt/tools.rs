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

//! The tools partition, where the toolchain bundles lie (adr/0024): by its
//! own type, apart from the store, plan and data that places.rs finds.

use super::entry::Entry;
use super::places::Extent;

/// The tools partition type, d2f862a1-c9ef-4427-b765-b5abdb9e9002, as the
/// GPT stores it.
pub(crate) const NONOS_TOOLS: [u8; 16] = [
    0xA1, 0x62, 0xF8, 0xD2, 0xEF, 0xC9, 0x27, 0x44, 0xB7, 0x65, 0xB5, 0xAB, 0xDB, 0x9E, 0x90, 0x02,
];

/// The one tools partition the table names; `None` for none or for more
/// than one, so the kernel never guesses which region the records mean.
pub(crate) fn tools(entries: &[Entry]) -> Option<Extent> {
    let mut found = entries.iter().filter(|e| e.type_guid == NONOS_TOOLS);
    let e = found.next()?;
    if found.next().is_some() {
        return None;
    }
    // entries() keeps only partitions with first <= last.
    Some(Extent { first: e.first, sectors: e.last - e.first + 1 })
}
