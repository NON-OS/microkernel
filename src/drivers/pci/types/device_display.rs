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

//! How a `PciDevice` reads in a log line. Apart from device.rs, which the
//! extraction includes, because Aeneas does not translate `core::fmt`.

use core::fmt;

use super::class_display::class_name;
use super::device::PciDevice;

impl fmt::Display for PciDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {:04x}:{:04x} {} [{}]",
            self.address,
            self.device_id_info.vendor_id,
            self.device_id_info.device_id,
            self.class_code,
            class_name(self.class_code.class)
        )
    }
}
