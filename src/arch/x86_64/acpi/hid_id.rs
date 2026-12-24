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

//! How a decoded `_HID` is compared with a known identifier, and the id
//! lists the kernel's AML search matches against: the platform I2C host
//! controllers, and the GPIO controllers with a static window. The AML
//! controller search and the device table both ask about the same hosts,
//! so each list lives here once: two copies could drift, and the broker
//! would then register a host the device table does not know, or the
//! reverse.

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

// Intel PCH GPIO `_HID`s with no sideband entry: Broxton and Gemini Lake
// declare each community as its own device with a static window, and the
// others are kept for firmware that writes static windows. The ids are
// recalled from what platforms' firmware publishes, not read from a
// document: unverified.
const INTEL_GPIO_STATIC: [&[u8]; 7] =
    [b"INT3452", b"INT3453", b"INT3450", b"INT34C3", b"INT34C6", b"INTC105E", b"INTC1083"];

// The AMD FCH GPIO bank, one static window. The ids are recalled from AMD
// platforms' published ACPI tables: unverified.
const AMD_GPIO: [&[u8]; 4] = [b"AMD0030", b"AMDI0030", b"AMDI0031", b"AMDI0033"];

/// True when the `_HID` names one of the platform I2C host controllers.
pub(crate) fn is_i2c_host(hid: &[u8; 8]) -> bool {
    I2C_HOSTS.iter().any(|&id| id_matches(hid, id))
}

/// True when the `_HID` names a GPIO controller whose window `_CRS` gives
/// outright, Intel or AMD; the sideband table holds the others.
pub(crate) fn is_static_gpio_controller(hid: &[u8; 8]) -> bool {
    INTEL_GPIO_STATIC.iter().chain(AMD_GPIO.iter()).any(|&id| id_matches(hid, id))
}
