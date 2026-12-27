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

//! The clients of the bus, the HID driver instances, known by the endpoint
//! each owns in the registry: once the registry names an owner for one, a
//! client whose pid owns none is gone. While it names none, nothing can be
//! told, and every client is taken to be there.

use nonos_libc::slice::service::service_lookup_into;

const CLIENTS: [&[u8]; 2] = [b"driver.i2c_hid0", b"driver.i2c_hid1"];

/// Whether `pid` may still be a client: it owns a HID driver's endpoint, or
/// the registry names no owner for any.
pub fn alive(pid: u32) -> bool {
    let mut named = false;
    for name in CLIENTS {
        let mut owner = 0u32;
        if service_lookup_into(name, None, Some(&mut owner)) >= 0 && owner != 0 {
            if owner == pid {
                return true;
            }
            named = true;
        }
    }
    !named
}
