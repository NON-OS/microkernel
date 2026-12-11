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

//! libc safe forms of the calls this stand-in fakes, each on the
//! the raw call of stand-in, under the names and paths libc gives them.

#![allow(dead_code, clippy::all)]

pub fn ipc_reply(p: u32, m: &[u8]) -> i64 {
    crate::mk_ipc_reply(p, m.as_ptr(), m.len())
}
pub fn ipc_recv_from(e: u64, b: &mut [u8], t: u64, s: &mut u32, _q: Option<&mut u64>) -> i64 {
    crate::mk_ipc_recv_from(e, b.as_mut_ptr(), b.len(), t, s)
}
pub mod slice {
    pub mod bytes {
        pub fn debug_line(l: &[u8]) -> i64 {
            if l.is_empty() {
                -22
            } else {
                crate::mk_debug(l.as_ptr(), l.len())
            }
        }
        pub fn proc_stat_into(b: &mut [u8]) -> i64 {
            let room = b.len().saturating_sub(184) / 136;
            let p = if room == 0 { core::ptr::null_mut() } else { b.as_mut_ptr() };
            crate::mk_proc_stat(p, room as u32)
        }
        pub fn proc_stat_one<T: super::out::Plain>(o: &mut T) -> i64 {
            crate::mk_proc_stat(o as *mut T as *mut u8, 1)
        }
    }
    pub mod service {
        pub fn service_register(n: &[u8], port: u32) -> i64 {
            crate::mk_service_register(n.as_ptr(), n.len(), port)
        }
        pub fn service_lookup_into(n: &[u8], port: Option<&mut u32>, pid: Option<&mut u32>) -> i64 {
            let pp = port.map_or(core::ptr::null_mut(), |p| p as *mut u32);
            let dp = pid.map_or(core::ptr::null_mut(), |p| p as *mut u32);
            crate::mk_service_lookup(n.as_ptr(), n.len(), pp, dp)
        }
        pub fn mmap_fresh(len: usize, prot: u32) -> Result<*mut u8, i64> {
            let p = crate::mk_mmap(core::ptr::null_mut(), len, prot as i32, 0x22, -1, 0);
            if (p as i64) < 0 {
                Err(p as i64)
            } else {
                Ok(p)
            }
        }
    }
    pub mod surface {
        pub fn surface_register(d: &crate::SurfaceDescriptor) -> i64 {
            crate::mk_surface_register(d)
        }
    }
    pub mod into {
        pub fn mmio_map_into(
            d: u64,
            e: u64,
            b: u32,
            f: u32,
            off: u64,
            l: u64,
            o: &mut crate::MmioMapOut,
        ) -> i64 {
            crate::mk_mmio_map(d, e, b, f, off, l, o)
        }
    }
    pub mod broker {
        pub fn device_list(c: u32, o: &mut [crate::DeviceRecord]) -> i64 {
            let p = if o.is_empty() { core::ptr::null_mut() } else { o.as_mut_ptr() };
            crate::mk_device_list(c as _, p, o.len() as u64)
        }
    }
    pub mod out {
        /// # Safety
        ///
        /// As those of libc: every bit pattern of the type is a value.
        pub unsafe trait Plain: Copy {}
    }
}
