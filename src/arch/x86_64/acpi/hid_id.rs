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

//! How a decoded `_HID` is compared with a known identifier, and the one
//! list of platform I2C host controllers. The AML controller search and the
//! device table both ask about the same hosts, so the list lives here once:
//! two copies could drift, and the broker would then register a host the
//! device table does not know, or the reverse.

/// The platform I2C host controllers declared in ACPI with an MMIO window
/// rather than found as a PCI function: the Intel Lynx Point and Wildcat
/// Point EISAIDs, the Bay Trail and Braswell string identifiers, and the
/// AMD I2C controllers.
const I2C_HOSTS: [&[u8]; 15] = [
    b"INT33C2",
    b"INT33C3",
    b"INT3432",
    b"INT3433",
    b"INT3442",
    b"INT3443",
    b"INT3444",
    b"INT3445",
    b"INT3446",
    b"INT3447",
    b"80860F41",
    b"808622C1",
    b"AMDI0010",
    b"AMDI0510",
    b"AMD0010",
];

/// Compare a decoded `_HID` with one identifier. A seven-character EISAID
/// leaves a zero in the last byte of the eight-byte field; an eight-character
/// string id fills all eight.
pub(crate) fn id_matches(hid: &[u8; 8], id: &[u8]) -> bool {
    if id.len() == 7 {
        &hid[..7] == id && hid[7] == 0
    } else {
        &hid[..] == id
    }
}

/// True when the `_HID` names one of the platform I2C host controllers.
pub(crate) fn is_i2c_host(hid: &[u8; 8]) -> bool {
    I2C_HOSTS.iter().any(|&id| id_matches(hid, id))
}
