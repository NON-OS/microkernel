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

//! The GTDT parser: a table it reads passed the header check and holds its
//! fixed part, the timers are the ones at their offsets, and the platform
//! timers are no more than the table counts, each block with eight frames
//! at most.

use crate::arch::aarch64::acpi::gtdt::{gtdt as parse, Gtdt};

fn u32_at(t: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(t[at..at + 4].try_into().unwrap())
}

/// Parse `t` as a GTDT and hold what comes back to the table.
pub fn gtdt(t: &[u8]) -> Option<Gtdt> {
    let g = parse(t).ok()?;
    let t = super::header(b"GTDT", t);
    let rev = t[8];
    assert!(t.len() >= if rev >= 3 { 104 } else { 96 }, "a fixed part past the table");
    assert_eq!(g.cnt_control_base, u64::from_le_bytes(t[36..44].try_into().unwrap()));
    assert_eq!((g.secure_el1.gsiv, g.el2.gsiv), (u32_at(t, 48), u32_at(t, 72)));
    assert_eq!(g.virtual_el2.is_some(), rev >= 3, "a virtual EL2 timer out of revision");
    let count = u32_at(t, 88) as usize;
    assert!(g.blocks.len() + g.watchdogs.len() <= count, "more timers than the table counts");
    assert!(g.blocks.iter().all(|b| b.frames.len() <= 8), "a block of more than eight frames");
    Some(g)
}
