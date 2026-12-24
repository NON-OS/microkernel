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

//! A battery or an adapter firmware names by a string _HID or _CID is found
//! as one named by its EISA integer (power/read.rs `find`).

use super::read::find;
use crate::platform::{DeviceInfo, HardwareId};

fn dev(id: u32, hid: HardwareId, cids: Vec<HardwareId>) -> DeviceInfo {
    DeviceInfo { id, hid: Some(hid), cids, uid: None, adr: None, sta: 0xF }
}

#[test]
fn a_battery_named_by_a_string_is_found() {
    let text = |t: &[u8]| HardwareId::Text(t.to_vec());
    let devices = [
        dev(1, text(b"PNP0C0A"), vec![]),
        dev(2, HardwareId::Eisa(*b"PNP0C0A"), vec![]),
        dev(3, text(b"XYZ0001"), vec![text(b"PNP0C0A\0")]),
        dev(4, text(b"ACPI0003"), vec![]),
        dev(5, text(b"PNP0C0AB"), vec![]),
    ];
    let p = find(&devices);
    let ids: Vec<u32> = p.batteries.iter().map(|b| b.id).collect();
    assert_eq!(ids, [1, 2, 3], "by string, by EISA integer, by a string _CID");
    assert_eq!(p.adapters.iter().map(|a| a.0).collect::<Vec<_>>(), [4]);
}
