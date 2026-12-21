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

//! The SPCR parser: a table it reads passed the header check, and every
//! field it returns is the one at its offset in the table.

use crate::arch::aarch64::acpi::spcr::{spcr as parse, Interface, Spcr};

fn u16_at(t: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([t[at], t[at + 1]])
}

fn u32_at(t: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(t[at..at + 4].try_into().unwrap())
}

/// Parse `t` as an SPCR and hold what comes back to the table.
pub fn spcr(t: &[u8]) -> Option<Spcr> {
    let s = parse(t).ok()?;
    let len = u32_at(t, 4) as usize;
    assert_eq!(&t[..4], b"SPCR", "read without its signature");
    assert!(len <= t.len(), "read past the bytes held");
    let t = &t[..len];
    assert_eq!(t.iter().fold(0u8, |a, b| a.wrapping_add(*b)), 0, "read with a bad sum");
    let rev = t[8];
    assert!(len >= 80 && (rev < 4 || len >= 88), "a table shorter than its revision");
    assert_eq!(s.base.space, t[40]);
    assert_eq!(s.base.address, u64::from_le_bytes(t[44..52].try_into().unwrap()));
    assert_eq!((s.interrupt_type, s.irq, s.gsiv), (t[52], t[53], u32_at(t, 54)));
    assert!(matches!(s.baud, None | Some(9600 | 19_200 | 57_600 | 115_200)), "a reserved rate");
    assert_eq!(s.pci.is_none(), u16_at(t, 64) == 0xFFFF, "a PCI port read from its absence");
    if let Some(pci) = s.pci {
        assert_eq!(pci, (t[75], t[68], t[69], t[70]), "a PCI address read from elsewhere");
    }
    let named =
        [(0x00, Interface::Ns16550), (0x03, Interface::Pl011), (0x12, Interface::Ns16550Gas)];
    match named.iter().find(|(code, _)| *code == t[36]) {
        Some((_, i)) => assert_eq!(s.interface, *i, "an interface read as another"),
        None => assert!(!matches!(s.interface, Interface::Ns16550 | Interface::Pl011)),
    }
    assert!(rev >= 3 || s.clock_hz.is_none(), "a clock before revision 3");
    assert!(rev >= 4 || s.precise_baud.is_none(), "a precise rate before revision 4");
    assert_eq!(s.namespace.is_some(), rev >= 4, "a namespace path out of revision");
    if let Some(path) = &s.namespace {
        let (n, at) = (usize::from(u16_at(t, 84)), usize::from(u16_at(t, 86)));
        assert!(!path.contains(&0), "a path past its terminator");
        assert!(n == 0 || (at >= 88 && at + n <= len), "a path outside the table tail");
        assert!(n > 0 || path.is_empty(), "a path the table does not give");
        assert!(n == 0 || t[at..at + n].starts_with(path), "a path read from elsewhere");
    }
    Some(s)
}
