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

//! The SRAT check: an independent walk of the table, held against what the
//! decoder keeps.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser::other::srat_entry::{entries, SratEntry, MAX_ENTRIES};

/// SRAT keeps, in table order, each enabled entry of a kind it reads that is
/// long enough for its kind, and each memory range with the base, length
/// and domain at their offsets.
pub(super) fn srat(t: &[u8]) {
    let u32_at = |e: &[u8], at: usize| u32::from_le_bytes(e[at..at + 4].try_into().unwrap());
    let u64_at = |e: &[u8], at: usize| u64::from_le_bytes(e[at..at + 8].try_into().unwrap());
    let (mut at, mut kept, mut ranges) = (48, 0usize, Vec::new());
    while let Some(e) = t.get(at + 1).and_then(|n| t.get(at..at + usize::from(*n))) {
        if e.len() < 2 {
            break;
        }
        let on = |f: usize| u32_at(e, f) & 1 != 0;
        let read = match (e[0], e.len()) {
            (0, 16..) => on(4),
            (1, 40..) => on(28),
            (2, 24..) => on(12),
            (3, 18..) => on(10),
            (5, 32..) => on(24) && e[3] <= 1,
            _ => false,
        };
        if read && kept < MAX_ENTRIES {
            kept += 1;
            if e[0] == 1 {
                ranges.push((u32_at(e, 2), u64_at(e, 8), u64_at(e, 16)));
            }
        }
        at += e.len();
    }
    let got = entries(t);
    assert_eq!(got.len(), kept, "an SRAT entry lost or added");
    let memory: Vec<_> = got
        .iter()
        .filter_map(|e| match e {
            SratEntry::Memory { domain, base, len, .. } => Some((*domain, *base, *len)),
            _ => None,
        })
        .collect();
    assert_eq!(memory, ranges, "a memory range read from elsewhere");
}
