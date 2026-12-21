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

//! SPCR by revision: a table that passes the header check is read field by
//! field from its own offsets, and one that does not is not read.

use super::build::spcr as table;
use crate::arch::aarch64::acpi::spcr::Interface;
use crate::check::spcr;

#[test]
fn every_revision_holds_to_its_table() {
    for rev in 1..=4 {
        let s = spcr(&table(rev, b"\\_SB.COM0\0")).expect("a table of each revision is read");
        assert_eq!((s.base.address, s.gsiv, s.baud), (0x0900_0000, 33, Some(115_200)));
        assert_eq!(s.clock_hz.is_some(), rev >= 3);
    }
}

#[test]
fn a_table_cut_unsealed_or_misnamed_is_not_read() {
    let t = table(4, b"");
    assert!(spcr(&t[..t.len() - 1]).is_none(), "a length past the bytes held");
    let mut bad = t.clone();
    bad[60] ^= 1;
    assert!(spcr(&bad).is_none(), "a bad sum");
    let mut bad = t;
    bad[..4].copy_from_slice(b"SPCX");
    assert!(spcr(&bad).is_none(), "another signature");
}

#[test]
fn a_namespace_path_stops_at_its_terminator() {
    let s = spcr(&table(4, b"\\_SB.U0\0tail")).unwrap();
    assert_eq!(s.namespace.as_deref(), Some(&b"\\_SB.U0"[..]));
}

#[test]
fn a_namespace_path_outside_the_table_tail_is_not_read() {
    let mut t = table(4, b"\\X\0");
    t[86..88].copy_from_slice(&20u16.to_le_bytes());
    let t = crate::check::seal(b"SPCR", &t);
    assert!(spcr(&t).is_none(), "a path inside the fixed part");
    let mut t = table(4, b"\\X\0");
    t[84..86].copy_from_slice(&40u16.to_le_bytes());
    let t = crate::check::seal(b"SPCR", &t);
    assert!(spcr(&t).is_none(), "a path past the end");
}

#[test]
fn a_pci_port_and_its_interface_come_from_their_offsets() {
    let mut t = table(3, b"");
    t[36] = 0x12;
    t[64..66].copy_from_slice(&0x8086u16.to_le_bytes());
    t[68..71].copy_from_slice(&[2, 3, 4]);
    t[75] = 1;
    let s = spcr(&crate::check::seal(b"SPCR", &t)).unwrap();
    assert_eq!((s.interface, s.pci), (Interface::Ns16550Gas, Some((1, 2, 3, 4))));
}
