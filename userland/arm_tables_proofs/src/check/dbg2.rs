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

//! The DBG2 parser: a table it reads passed the header check, it keeps no
//! more devices than the table counts or the cap allows, and every device
//! lies inside the table with no more registers than its own count, each
//! register's address and size at the offsets the device gives.

use alloc::vec::Vec;

use crate::arch::aarch64::acpi::dbg2::{dbg2 as parse, Dbg2Device, MAX_DEVICES, MAX_REGISTERS};

fn u16_at(t: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([t[at], t[at + 1]]))
}

/// Parse `t` as a DBG2 and hold what comes back to the table.
pub fn dbg2(t: &[u8]) -> Option<Vec<Dbg2Device>> {
    let d = parse(t).ok()?;
    let t = super::header(b"DBG2", t);
    let count = u32::from_le_bytes(t[40..44].try_into().unwrap()) as usize;
    assert!(d.len() <= count.min(MAX_DEVICES), "more devices than the table counts");
    let mut at = u32::from_le_bytes(t[36..40].try_into().unwrap()) as usize;
    for dev in &d {
        let len = u16_at(t, at + 1);
        assert!(len >= 22 && at + len <= t.len(), "a device past the table");
        let s = &t[at..at + len];
        assert!(dev.registers.len() == usize::from(s[3]).min(MAX_REGISTERS), "a register lost");
        assert_eq!((dev.port_type, dev.subtype), (u16_at(s, 12) as u16, u16_at(s, 14) as u16));
        let (regs, sizes) = (u16_at(s, 18), u16_at(s, 20));
        for (i, (gas, size)) in dev.registers.iter().enumerate() {
            let at = regs + 12 * i + 4;
            assert_eq!(gas.address, u64::from_le_bytes(s[at..at + 8].try_into().unwrap()));
            let at = sizes + 4 * i;
            assert_eq!(
                *size,
                u32::from_le_bytes(s[at..at + 4].try_into().unwrap()),
                "a size from elsewhere"
            );
        }
        assert!(!dev.namespace.contains(&0), "a path past its terminator");
        if u16_at(s, 4) == 0 {
            assert!(dev.namespace.is_empty(), "a path the device does not give");
        } else {
            assert!(u16_at(s, 6) >= 22, "a path inside the device header");
        }
        at += len;
    }
    Some(d)
}
