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
//! libc `slice` as far as the installer server names it: the real
//! spawn.rs, and service_lookup_into on the real mk_service_lookup of libc, each
//! output optional as libc is.

#[path = "../../../libc/src/slice/spawn.rs"]
pub mod spawn;

pub mod service {
    pub use crate::maps::mmap_fresh;

    pub fn service_lookup_into(name: &[u8], port: Option<&mut u32>, pid: Option<&mut u32>) -> i64 {
        let pp = port.map_or(core::ptr::null_mut(), |p| p as *mut u32);
        let dp = pid.map_or(core::ptr::null_mut(), |p| p as *mut u32);
        crate::mk_service_lookup(name.as_ptr(), name.len(), pp, dp)
    }
}
