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

//! MkAcpiPlatformDevice: the record of a platform controller (the kernel
//! `broker/acpi/platform_wire.rs` lays it out) handed over for the device
//! table; the answer is the broker device id, new or already there.

use super::acpi::{ok, tag4, Errno};
use nonos_libc::syscall_raw;

const PLATFORM: i64 = tag4(b"MAPD");

pub fn platform_device(record: &[u8]) -> Result<u64, Errno> {
    let (ptr, len) = (record.as_ptr() as u64, record.len() as u64);
    // SAFETY: the kernel reads `len` bytes at `ptr`, both taken from `record`, a slice borrowed for
    // the call.
    ok(unsafe { syscall_raw(PLATFORM, [ptr, len, 0, 0, 0, 0]) })
}
