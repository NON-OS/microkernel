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

//! What the fuzz target and the tests ask of each table decoder: any bytes
//! are read without a panic, and what comes back stays inside what the table
//! may say. Each function asserts for one table; `all` runs them on one input.

use crate::arch::x86_64::acpi::parser::madt::walk::{structures, MAX_STRUCTURES, STRUCTURES_AT};
use crate::arch::x86_64::acpi::parser::other::hmat_entry::{self, MAX_STRUCTURES as HMAT_MAX};
use crate::arch::x86_64::acpi::parser::other::hpet_decode::{hpet_base, HPET_LEN};
use crate::arch::x86_64::acpi::parser::other::lpit_entry::{states, MAX_STATES};
use crate::arch::x86_64::acpi::parser::other::mcfg_decode::{windows, MAX_WINDOWS};
use crate::arch::x86_64::acpi::parser::other::slit_matrix::{matrix, LOCAL, MAX_LOCALITIES};
use crate::arch::x86_64::acpi::parser::other::srat_entry::{entries, MAX_ENTRIES};
use crate::arch::x86_64::acpi::parser::other::wdat_entry::{self, MAX_ENTRIES as WDAT_MAX};

fn declared(t: &[u8]) -> usize {
    t.get(4..8).map_or(0, |h| u32::from_le_bytes([h[0], h[1], h[2], h[3]]) as usize).min(t.len())
}

/// MADT structures are each as long as their own length byte, at least two,
/// lie in the declared table and number at most `MAX_STRUCTURES`.
pub fn madt(t: &[u8]) {
    let (mut n, mut used) = (0, 0);
    for s in structures(t) {
        assert!(s.len() >= 2 && usize::from(s[1]) == s.len());
        (n, used) = (n + 1, used + s.len());
    }
    assert!(n <= MAX_STRUCTURES && STRUCTURES_AT + used <= declared(t).max(STRUCTURES_AT));
}

/// MCFG windows have a base and a bus range in order, at most `MAX_WINDOWS`,
/// and are, in table order, the allocations an independent walk finds.
pub fn mcfg(t: &[u8]) {
    let w = windows(t);
    assert!(w.len() <= MAX_WINDOWS);
    assert!(w.iter().all(|w| w.base != 0 && w.start_bus <= w.end_bus));
    let t = &t[..declared(t)];
    let walked: alloc::vec::Vec<_> = (0..MAX_WINDOWS)
        .map(|i| 44 + 16 * i)
        .take_while(|at| at + 16 <= t.len())
        .map(|at| {
            (u64::from_le_bytes(t[at..at + 8].try_into().unwrap()), t[at + 10], t[at + 11], at)
        })
        .filter(|(base, start, end, _)| *base != 0 && start <= end)
        .map(|(base, start, end, at)| {
            (base, u16::from_le_bytes([t[at + 8], t[at + 9]]), start, end)
        })
        .collect();
    let read: alloc::vec::Vec<_> =
        w.iter().map(|w| (w.base, w.segment, w.start_bus, w.end_bus)).collect();
    assert_eq!(read, walked, "a window lost, added or read from elsewhere");
}

/// An HPET base comes only from a table that holds it, in memory space, and
/// is the address of its GAS at 44.
pub fn hpet(t: &[u8]) {
    if let Some(base) = hpet_base(t) {
        assert!(base != 0 && declared(t) >= HPET_LEN && t[40] == 0);
        assert_eq!(
            base,
            u64::from_le_bytes(t[44..52].try_into().unwrap()),
            "a base from elsewhere"
        );
    }
}

/// A SLIT matrix is square, at most `MAX_LOCALITIES` a side, 10 on its
/// diagonal and more than 10 off it.
pub fn slit(t: &[u8]) {
    if let Some((n, m)) = matrix(t) {
        assert!((1..=MAX_LOCALITIES).contains(&n) && m.len() == n * n);
        let sound = |(i, d): (usize, &u8)| if i / n == i % n { *d == LOCAL } else { *d > LOCAL };
        assert!(m.iter().enumerate().all(sound));
    }
}

/// SRAT, LPIT, HMAT and WDAT read at most what each keeps, and an HMAT
/// matrix has one entry for each initiator and target pair.
pub fn bounded(t: &[u8]) {
    assert!(entries(t).len() <= MAX_ENTRIES);
    assert!(states(t).len() <= MAX_STATES);
    let h = hmat_entry::structures(t);
    assert!(h.attributes.len() + h.matrices.len() <= HMAT_MAX);
    for m in &h.matrices {
        assert!(m.initiators.len() <= 256 && m.targets.len() <= 256 && m.data_type <= 5);
        assert_eq!(m.entries.len(), m.initiators.len() * m.targets.len());
    }
    if let Some(w) = wdat_entry::wdat(t) {
        assert!(w.entries.len() + w.malformed as usize <= WDAT_MAX);
        assert!(w.entries.iter().all(|i| i.reg.space <= 1 && i.reg.bit_offset < 64));
    }
}

/// Every check on one input.
pub fn all(t: &[u8]) {
    madt(t);
    mcfg(t);
    hpet(t);
    slit(t);
    bounded(t);
}
