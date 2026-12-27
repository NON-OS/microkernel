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

pub fn ipc_send(e: u64, m: &[u8]) -> i64 {
    crate::mk_ipc_send(e, m.as_ptr(), m.len())
}
pub fn ipc_send_to_pid(p: u32, m: &[u8]) -> i64 {
    crate::mk_ipc_send_to_pid(p, m.as_ptr(), m.len())
}
pub fn ipc_reply(p: u32, m: &[u8]) -> i64 {
    crate::mk_ipc_reply(p, m.as_ptr(), m.len())
}
pub fn ipc_recv_from(e: u64, b: &mut [u8], t: u64, s: &mut u32, _q: Option<&mut u64>) -> i64 {
    crate::mk_ipc_recv_from(e, b.as_mut_ptr(), b.len(), t, s)
}
pub fn ipc_call(e: u64, q: &[u8], r: &mut [u8], t: u64) -> i64 {
    match t {
        0 => crate::mk_ipc_call(e, q.as_ptr(), q.len(), r.as_mut_ptr(), r.len()),
        t => crate::mk_ipc_call_timeout(e, q.as_ptr(), q.len(), r.as_mut_ptr(), r.len(), t),
    }
}
pub fn random_fill(b: &mut [u8]) -> i64 {
    crate::crypto_random(b.as_mut_ptr(), b.len())
}
pub fn hash_into(a: u64, d: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_hash(a, d.as_ptr(), d.len(), o.as_mut_ptr(), o.len())
}
pub fn time_rtc_into(o: &mut crate::RtcTime) -> i64 {
    crate::mk_time_rtc(o)
}
pub fn attest_status_into(o: &mut crate::AttestStatus) -> i64 {
    crate::mk_attest_status(o)
}
pub mod slice {
    pub use crate::dev::{spawn, spawn_release};
    /// the debug_held of libc, as a process that holds Debug answers it.
    pub mod debug_held {
        pub fn debug_line_if_held(l: &[u8]) -> i64 {
            super::bytes::debug_line(l)
        }
    }
    pub mod bytes {
        /// No kernel started this process, so it has no argv.
        pub fn args_into(_: &mut [u8]) -> i64 {
            0
        }
        pub fn debug_line(l: &[u8]) -> i64 {
            if l.is_empty() {
                -22
            } else {
                crate::mk_debug(l.as_ptr(), l.len())
            }
        }
        pub fn proc_output_into(pid: u32, b: &mut [u8]) -> i64 {
            crate::mk_proc_output(pid, b.as_mut_ptr(), b.len())
        }
        pub fn proc_input(pid: u64, b: &[u8]) -> i64 {
            crate::mk_proc_input(pid, b.as_ptr(), b.len() as u64)
        }
        pub fn stdin_read(b: &mut [u8]) -> i64 {
            crate::mk_stdin_read(b.as_mut_ptr(), b.len() as u64)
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
    /// the broker of libc: the host lists no device.
    pub mod broker {
        pub fn device_list(_class: u32, _out: &mut [crate::DeviceRecord]) -> i64 {
            0
        }
    }
    pub mod into {
        pub fn surface_attach_into(_handle: u64, _out: &mut crate::SurfaceDescriptor) -> i64 {
            -38
        }
    }
    pub mod display {
        pub fn display_size(d: u32) -> Result<(u32, u32), i64> {
            let (mut w, mut h) = (0u32, 0u32);
            match crate::nonos_display_dimensions(d, &mut w, &mut h) {
                rc if rc < 0 => Err(rc),
                _ => Ok((w, h)),
            }
        }
    }
    pub mod out {
        /// # Safety
        ///
        /// As those of libc: every bit pattern of the type is a value.
        pub unsafe trait Plain: Copy {}
    }
}
