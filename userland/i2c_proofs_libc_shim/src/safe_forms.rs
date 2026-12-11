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
pub fn ipc_call(e: u64, q: &[u8], r: &mut [u8], t: u64) -> i64 {
    crate::mk_ipc_call_timeout(e, q.as_ptr(), q.len(), r.as_mut_ptr(), r.len(), t)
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
    }
    pub mod service {
        pub fn service_lookup_into(n: &[u8], port: Option<&mut u32>, pid: Option<&mut u32>) -> i64 {
            let pp = port.map_or(core::ptr::null_mut(), |p| p as *mut u32);
            let dp = pid.map_or(core::ptr::null_mut(), |p| p as *mut u32);
            crate::mk_service_lookup(n.as_ptr(), n.len(), pp, dp)
        }
    }
    pub mod surface {
        pub fn input_event_post(e: &crate::InputEvent) -> i64 {
            crate::mk_input_event_post(e)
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
