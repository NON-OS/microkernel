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

//! DBG2: the devices a table counts are read inside it, and a table whose
//! device runs past it, or whose path sits in a device header, is not.

use super::build::{device, le, table};
use crate::check::dbg2;

fn dbg2_table(devices: &[alloc::vec::Vec<u8>], count: u32) -> alloc::vec::Vec<u8> {
    table(b"DBG2", 0, &[le(44, 4), le(u64::from(count), 4), devices.concat()].concat())
}

#[test]
fn the_devices_counted_are_read_inside_the_table() {
    let d = dbg2(&dbg2_table(&[device(0x8000, b"\\_SB.COM0\0"), device(0x8002, b"")], 2)).unwrap();
    assert_eq!(d.len(), 2);
    assert_eq!(d[0].namespace, b"\\_SB.COM0");
    assert_eq!((d[1].port_type, d[1].registers.len()), (0x8002, 1));
}

#[test]
fn a_device_past_the_table_or_a_path_in_its_header_is_refused() {
    assert!(dbg2(&dbg2_table(&[device(0x8000, b"")], 2)).is_none(), "a second device absent");
    let mut d = device(0x8000, b"\\X\0");
    d[6..8].copy_from_slice(&le(4, 2));
    assert!(dbg2(&dbg2_table(&[d], 1)).is_none(), "a path inside the device header");
}

#[test]
fn no_more_devices_are_kept_than_the_cap() {
    let devices: alloc::vec::Vec<_> = (0..20).map(|_| device(0x8000, b"")).collect();
    let d = dbg2(&dbg2_table(&devices, 20)).unwrap();
    assert_eq!(d.len(), crate::arch::aarch64::acpi::dbg2::MAX_DEVICES);
}
