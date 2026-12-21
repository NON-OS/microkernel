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

//! The WDAT check: an independent walk of the instructions, held against
//! what the decoder keeps and what it counts as malformed.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser::other::wdat_entry::{wdat, MAX_ENTRIES};

/// WDAT reads, at most `MAX_ENTRIES`, the instructions its count names that
/// the table holds; it keeps, in order, those of a known kind on a memory
/// or I/O register, each with its action, address, value and mask at their
/// offsets, and counts the rest as malformed.
pub(super) fn wdat_check(t: &[u8]) {
    let Some(w) = wdat(t) else {
        assert!(t.len() < 68, "a whole watchdog header refused");
        return;
    };
    let u32_at = |s: &[u8], at: usize| u32::from_le_bytes(s[at..at + 4].try_into().unwrap());
    let count = (u32_at(t, 64) as usize).min(MAX_ENTRIES);
    let read: Vec<&[u8]> = t[68..].chunks_exact(24).take(count).collect();
    let kept: Vec<_> = read
        .iter()
        .filter(|e| e[1] & 0x7F <= 3 && e[4] <= 1 && e[6] < 64)
        .map(|e| {
            (e[0], u64::from_le_bytes(e[8..16].try_into().unwrap()), u32_at(e, 16), u32_at(e, 20))
        })
        .collect();
    let got: Vec<_> =
        w.entries.iter().map(|i| (i.action, i.reg.address, i.value, i.mask)).collect();
    assert_eq!(got, kept, "a WDAT instruction lost, added or read from elsewhere");
    assert_eq!(w.malformed as usize, read.len() - kept.len(), "a malformed count off");
    assert_eq!(w.period_ms, u32_at(t, 48), "a period read from elsewhere");
}
