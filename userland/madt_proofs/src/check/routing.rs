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

//! The routing records an independent walk of the MADT finds: the IO-APICs,
//! the interrupt overrides and the NMI lines, each from a structure long
//! enough for its record, in table order and field by field.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser::madt::walk::structures;
use crate::arch::x86_64::acpi::AcpiData;

fn u16_at(s: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([s[at], s[at + 1]])
}

fn u32_at(s: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(s[at..at + 4].try_into().unwrap())
}

/// Hold the IO-APICs, overrides and NMI lines of `d` to the structures of
/// `table`.
pub(super) fn routing(table: &[u8], d: &AcpiData) {
    let (mut ioapics, mut overrides, mut nmis) = (Vec::new(), Vec::new(), Vec::new());
    for s in structures(table) {
        match (s[0], s.len()) {
            (1, 12..) => ioapics.push((s[2], u64::from(u32_at(s, 4)), u32_at(s, 8))),
            (2, 10..) => {
                let f = u16_at(s, 8);
                overrides.push((s[3], u32_at(s, 4), (f & 3) as u8, (f >> 2 & 3) as u8));
            }
            (4, 6..) => {
                let uid = if s[2] == 0xFF { u32::MAX } else { u32::from(s[2]) };
                nmis.push((uid, s[5], u16_at(s, 3)));
            }
            (10, 12..) => nmis.push((u32_at(s, 4), s[8], u16_at(s, 2))),
            _ => {}
        }
    }
    let got: Vec<_> = d.ioapics.iter().map(|i| (i.id, i.address, i.gsi_base)).collect();
    assert_eq!(got, ioapics, "an IO-APIC lost, added or read from elsewhere");
    let got: Vec<_> =
        d.overrides.iter().map(|o| (o.source_irq, o.gsi, o.polarity, o.trigger_mode)).collect();
    assert_eq!(got, overrides, "an override lost, added or read from elsewhere");
    let got: Vec<_> = d.nmis.iter().map(|n| (n.processor_uid, n.lint, n.flags)).collect();
    assert_eq!(got, nmis, "an NMI line lost, added or read from elsewhere");
}
