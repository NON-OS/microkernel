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

//! The kernel devices as capsule_acpi looks at them (mode 0, its own
//! look): each its PCI function and namespace path, for `bus_key`.

use super::bus_key::Known;
use crate::sys::device_name::device_name;
use crate::sys::function_of::{function_of, Asker};
use alloc::vec::Vec;
use nonos_libc::{slice::broker::device_list, DeviceRecord};

const MAX_DEVICES: usize = 256;

pub fn known() -> Vec<Known> {
    let mut buf = alloc::vec![DeviceRecord::empty(); MAX_DEVICES];
    let n = device_list(0, &mut buf[..MAX_DEVICES as usize]);
    let count = if n > 0 { (n as usize).min(MAX_DEVICES) } else { 0 };
    let each = buf[..count].iter().map(|r| Known {
        device_id: r.device_id,
        bdf: function_of(Asker::Capsule, r.device_id).ok(),
        path: device_name(Asker::Capsule, r.device_id).map_or(Vec::new(), |n| n.path),
    });
    each.collect()
}
