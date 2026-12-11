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
//! Naming services, and fresh memory, over slices and values.

use super::super::syscall::{call_raw, N_MK_MMAP, N_MK_SERVICE_LOOKUP, N_MK_SERVICE_REGISTER};

/// Register this process as the service `name` on `port`.
pub fn service_register(name: &[u8], port: u32) -> i64 {
    let args = [name.as_ptr() as u64, name.len() as u64, port as u64, 0, 0, 0];
    // SAFETY: the kernel reads `name` within its length, borrowed for the call.
    unsafe { call_raw(N_MK_SERVICE_REGISTER, args) }
}

/// The port and pid of the service `name`.
pub fn service_lookup(name: &[u8]) -> Result<(u32, u32), i64> {
    let (mut port, mut pid) = (0u32, 0u32);
    let (pp, dp) = (&mut port as *mut u32 as u64, &mut pid as *mut u32 as u64);
    // SAFETY: the kernel reads `name` within its length and writes one u32 at
    // each of `port` and `pid`, locals borrowed for the call.
    let rc = unsafe {
        call_raw(N_MK_SERVICE_LOOKUP, [name.as_ptr() as u64, name.len() as u64, pp, dp, 0, 0])
    };
    if rc < 0 {
        Err(rc)
    } else {
        Ok((port, pid))
    }
}

/// `service_lookup` into the outputs of the caller, each optional, as
/// `mk_service_lookup` with a null for one not wanted.
pub fn service_lookup_into(name: &[u8], port: Option<&mut u32>, pid: Option<&mut u32>) -> i64 {
    let pp = port.map_or(0, |p| p as *mut u32 as u64);
    let dp = pid.map_or(0, |p| p as *mut u32 as u64);
    let args = [name.as_ptr() as u64, name.len() as u64, pp, dp, 0, 0];
    // SAFETY: the kernel reads `name` within its length and writes one u32 at
    // each output given, each a `&mut u32` held for the call; 0 is none.
    unsafe { call_raw(N_MK_SERVICE_LOOKUP, args) }
}

/// `len` bytes of fresh zeroed memory at an address the kernel picks, with
/// `prot` (and MAP_GUARDED, 0x100, for guard pages). Nothing already mapped
/// is touched, so no live borrow can be.
pub fn mmap_fresh(len: usize, prot: u32) -> Result<*mut u8, i64> {
    // SAFETY: no pointer goes in: address 0 lets the kernel pick a range no
    // mapping holds.
    let rc = unsafe { call_raw(N_MK_MMAP, [0, len as u64, prot as u64, 0, 0, 0]) };
    if rc < 0 {
        Err(rc)
    } else {
        Ok(rc as *mut u8)
    }
}
