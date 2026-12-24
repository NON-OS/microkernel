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

//! The line for a device that left, by where it sat. Ports from 0x80 up
//! are the virtual ports driver.usb_hub0 parks a device below a hub on
//! (nonos_usb_virt `VPORT_BASE`): their number names no socket, so the
//! line says the device was below a hub, gone with its hub or alone.

/// The first virtual port.
const BELOW_A_HUB: u8 = 0x80;

/// A device on a root port. The boot row usb-kbd-unplug waits for its
/// first words.
pub const GONE_ROOT: &[u8] =
    b"HID device unplugged, its slot is given back; every key and button it held is let up";
/// A device below a hub.
pub const GONE_BELOW_HUB: &[u8] = b"HID device below a hub unplugged, with its hub or alone; its slot is given back and every key and button it held is let up";

pub fn gone_line(port: u8) -> &'static [u8] {
    if port >= BELOW_A_HUB {
        GONE_BELOW_HUB
    } else {
        GONE_ROOT
    }
}
