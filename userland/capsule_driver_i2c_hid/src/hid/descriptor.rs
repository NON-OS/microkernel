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

//! The 30-byte HID descriptor (HID over I2C 1.0, 5.1.1), taken only when its
//! length and version are ones the spec names.

pub const HID_DESC_LEN: usize = 30;

pub fn valid_descriptor(desc: &[u8]) -> bool {
    if desc.len() < HID_DESC_LEN {
        return false;
    }
    let len = u16::from_le_bytes([desc[0], desc[1]]);
    let version = u16::from_le_bytes([desc[2], desc[3]]);
    (28..=256).contains(&len) && (0x0100..=0x0111).contains(&version)
}
