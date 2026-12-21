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

//! The processors an independent reading of the MADT names, by the rules
//! the kernel follows: an entry counts when it is enabled, or online capable
//! from revision 5; the reserved ids 0xFF and 0xFFFFFFFF are no processor;
//! an x2APIC entry below 255 repeats an xAPIC one whenever the table has a
//! usable xAPIC processor; and a second entry for an id is dropped.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser::madt::walk::structures;
use crate::arch::x86_64::acpi::AcpiData;

fn u32_at(s: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(s[at..at + 4].try_into().unwrap())
}

/// Hold the processors of `d` to the processor entries of `table`.
pub(super) fn processors(table: &[u8], d: &AcpiData) {
    let rev = table[8];
    let usable = |flags: u32| flags & 1 != 0 || (rev >= 5 && flags & 2 != 0);
    // (apic id, uid, is x2APIC, flags) of every processor entry, in order.
    let entries: Vec<(u32, u32, bool, u32)> = structures(table)
        .filter_map(|s| match (s[0], s.len()) {
            (0, 8..) => Some((u32::from(s[3]), u32::from(s[2]), false, u32_at(s, 4))),
            (9, 16..) => Some((u32_at(s, 4), u32_at(s, 12), true, u32_at(s, 8))),
            _ => None,
        })
        .collect();
    let xapic = entries.iter().any(|&(id, _, x2, f)| !x2 && usable(f) && id != 0xFF);
    let mut want: Vec<(u32, u32, bool, bool)> = Vec::new();
    for &(id, uid, x2, flags) in &entries {
        let reserved = if x2 { id == u32::MAX || (xapic && id < 0xFF) } else { id == 0xFF };
        if usable(flags) && !reserved && want.iter().all(|w| w.0 != id) {
            want.push((id, uid, x2, flags & 1 != 0));
        }
    }
    let got: Vec<_> =
        d.processors.iter().map(|p| (p.apic_id, p.processor_uid, p.is_x2apic, p.enabled)).collect();
    assert_eq!(got, want, "a processor lost, added or read from elsewhere");
}
