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

pub fn random_fill(b: &mut [u8]) -> i64 {
    crate::crypto_random(b.as_mut_ptr(), b.len())
}
pub fn encrypt_into(a: u64, k: &[u8; 32], n: &[u8; 12], i: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_encrypt(a, k.as_ptr(), n.as_ptr(), i.as_ptr(), i.len() as u64, o.as_mut_ptr())
}
pub fn decrypt_into(a: u64, k: &[u8; 32], n: &[u8; 12], i: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_decrypt(a, k.as_ptr(), n.as_ptr(), i.as_ptr(), i.len() as u64, o.as_mut_ptr())
}
/// # Safety
///
/// As libc `syscall_raw`: the stand-in takes the call as `mk_syscall_raw` does.
pub unsafe fn syscall_raw(n: i64, a: [u64; 6]) -> i64 {
    crate::mk_syscall_raw(n, a)
}
pub fn mk_thread_group(pid: u32) -> i64 {
    crate::mk_syscall_raw(u32::from_le_bytes(*b"MTGR") as i64, [pid as u64, 0, 0, 0, 0, 0])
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
        pub fn store_read(l: u64, b: &mut [u8]) -> i64 {
            crate::mk_store_read(l, b.as_mut_ptr(), b.len())
        }
        pub fn store_write(l: u64, b: &[u8]) -> i64 {
            crate::mk_store_write(l, b.as_ptr(), b.len())
        }
        pub use super::super::mk_thread_group;
    }
    pub mod out {
        /// # Safety
        ///
        /// As those of libc: every bit pattern of the type is a value.
        pub unsafe trait Plain: Copy {}
    }
}
