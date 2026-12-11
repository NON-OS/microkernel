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
pub fn hmac_sha256_into(k: &[u8], d: &[u8], o: &mut [u8; 32]) -> i64 {
    crate::crypto_hmac_sha256(k.as_ptr(), k.len(), d.as_ptr(), d.len(), o.as_mut_ptr())
}
pub fn hkdf_sha256_into(f: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_hkdf_sha256(f.as_ptr(), f.len(), o.as_mut_ptr(), o.len())
}
pub fn x25519_public_into(p: &[u8; 32], o: &mut [u8; 32]) -> i64 {
    crate::crypto_x25519_public(p.as_ptr(), o.as_mut_ptr())
}
pub fn x25519_shared_into(p: &[u8; 32], q: &[u8; 32], o: &mut [u8; 32]) -> i64 {
    crate::crypto_x25519_shared(p.as_ptr(), q.as_ptr(), o.as_mut_ptr())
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
    pub mod out {
        /// # Safety
        ///
        /// As those of libc: every bit pattern of the type is a value.
        pub unsafe trait Plain: Copy {}
    }
}
