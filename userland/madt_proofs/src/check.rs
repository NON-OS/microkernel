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

//! What the fuzz target and the tests ask of the MADT parser. The table is
//! copied into a buffer at least as long as the fixed header, and its
//! declared length is cut to the bytes held, so the shipped `parse_madt`
//! reads only memory the buffer owns. Then each record is held to what its
//! structure can say.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser::madt::parse::parse_madt;
use crate::arch::x86_64::acpi::parser::madt::walk::structures;
use crate::arch::x86_64::acpi::parser::state::TableRegistry;
use crate::arch::x86_64::acpi::tables::{Madt, SIG_MADT};
use crate::arch::x86_64::acpi::AcpiData;

/// The registry `parse_madt` fills from `table`, held to the properties
/// below; `table` is any bytes.
pub fn madt(table: &[u8]) -> AcpiData {
    let mut buf = table.to_vec();
    buf.resize(buf.len().max(core::mem::size_of::<Madt>()), 0);
    let held = buf.len().min(u32::MAX as usize) as u32;
    let declared = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
    buf[4..8].copy_from_slice(&declared.min(held).to_le_bytes());
    let mut registry = TableRegistry::new();
    registry.tables.insert(SIG_MADT, buf.as_ptr() as u64);
    parse_madt(&mut registry);
    let count = |t: u8| structures(&buf).filter(|s| s[0] == t).count();
    let d = registry.data;
    let mut ids: Vec<u32> = d.processors.iter().map(|p| p.apic_id).collect();
    ids.sort_unstable();
    assert!(ids.windows(2).all(|w| w[0] != w[1]), "an APIC id recorded twice");
    assert!(d.processors.len() <= count(0) + count(9));
    assert!(d.ioapics.len() <= count(1) && d.overrides.len() <= count(2));
    assert!(d.nmis.len() <= count(4) + count(10));
    assert!(d.ioapics.iter().all(|i| i.address <= u64::from(u32::MAX)));
    assert!(d.overrides.iter().all(|o| o.polarity <= 3 && o.trigger_mode <= 3));
    let header = u64::from(u32::from_le_bytes([buf[36], buf[37], buf[38], buf[39]]));
    let lapic = structures(&buf)
        .filter(|s| s[0] == 5 && s.len() >= 12)
        .last()
        .map_or(header, |s| u64::from_le_bytes(s[4..12].try_into().unwrap()));
    assert_eq!(d.lapic_address, lapic, "a local APIC address from neither header nor override");
    assert_eq!(d.has_legacy_pics, buf[40] & 1 != 0, "legacy PICs read from elsewhere");
    d
}
