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

//! The GIC MADT parser: a table it reads passed the header check, and the
//! GIC structures it keeps are, in order and by type, the ones a walk of
//! the table finds, each long enough for its type and with its identity
//! and base at their offsets.

use crate::arch::aarch64::acpi::madt::{madt_gic as parse, Gic, MAX_STRUCTURES};

/// Parse `t` as an MADT and hold what comes back to the table.
pub fn madt(t: &[u8]) -> Option<Gic> {
    let g = parse(t).ok()?;
    let t = super::header(b"APIC", t);
    let (mut at, mut seen, mut counts) = (44, 0, [0usize; 4]);
    while at < t.len() && seen < MAX_STRUCTURES {
        let (kind, len) = (t[at], usize::from(t[at + 1]));
        assert!(len >= 2 && at + len <= t.len(), "a structure past the table");
        if let Some(i) = [0x0B, 0x0C, 0x0E, 0x0F].iter().position(|k| *k == kind) {
            assert!(len >= [76, 24, 16, 20][i], "a structure shorter than its type");
            let u64_at = |o: usize| u64::from_le_bytes(t[at + o..at + o + 8].try_into().unwrap());
            let n = counts[i];
            match i {
                0 => {
                    let uid = u32::from_le_bytes(t[at + 8..at + 12].try_into().unwrap());
                    let c = g.gicc[n];
                    assert_eq!((c.uid, c.mpidr), (uid, u64_at(68)), "a GICC read from elsewhere");
                }
                1 => assert_eq!(g.gicd[n].base, u64_at(8), "a GICD base from elsewhere"),
                2 => assert_eq!(g.gicr[n].base, u64_at(4), "a GICR base from elsewhere"),
                _ => assert_eq!(g.its[n].base, u64_at(8), "an ITS base from elsewhere"),
            }
            counts[i] += 1;
        }
        (at, seen) = (at + len, seen + 1);
    }
    let kept = [g.gicc.len(), g.gicd.len(), g.gicr.len(), g.its.len()];
    assert_eq!(kept, counts, "a GIC structure lost or added");
    Some(g)
}
