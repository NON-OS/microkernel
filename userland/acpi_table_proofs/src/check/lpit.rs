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

//! The LPIT check: an independent walk of the table, held against the
//! native C-states the decoder keeps.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser::other::lpit_entry::{states, MAX_STATES};

/// LPIT keeps, in table order and at most `MAX_STATES`, each native C-state
/// of a whole structure, with its id, flags, timings and counter address at
/// their offsets.
pub(super) fn lpit(t: &[u8]) {
    let u32_at = |s: &[u8], at: usize| u32::from_le_bytes(s[at..at + 4].try_into().unwrap());
    let u64_at = |s: &[u8], at: usize| u64::from_le_bytes(s[at..at + 8].try_into().unwrap());
    let (mut at, mut want) = (36, Vec::new());
    while at + 8 <= t.len() {
        let len = u32_at(t, at + 4) as usize;
        if len < 8 || at + len > t.len() {
            break;
        }
        let s = &t[at..at + len];
        if u32_at(s, 0) == 0 && len >= 56 && want.len() < MAX_STATES {
            let (flags, address) = (u32_at(s, 12), u64_at(s, 40));
            let counter = (flags & 2 == 0 && address != 0).then_some(address);
            let id = u16::from_le_bytes([s[8], s[9]]);
            want.push((id, flags & 1 != 0, u32_at(s, 28), u32_at(s, 32), counter));
        }
        at += len;
    }
    let got: Vec<_> = states(t)
        .iter()
        .map(|s| (s.id, s.disabled, s.min_residency_us, s.latency_us, s.counter.map(|c| c.address)))
        .collect();
    assert_eq!(got, want, "an LPIT state lost, added or read from elsewhere");
}
