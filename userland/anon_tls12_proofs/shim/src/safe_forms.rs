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
pub fn hash_into(a: u64, d: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_hash(a, d.as_ptr(), d.len(), o.as_mut_ptr(), o.len())
}
pub fn hmac_sha256_into(k: &[u8], d: &[u8], o: &mut [u8; 32]) -> i64 {
    crate::crypto_hmac_sha256(k.as_ptr(), k.len(), d.as_ptr(), d.len(), o.as_mut_ptr())
}
pub fn hkdf_sha256_into(f: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_hkdf_sha256(f.as_ptr(), f.len(), o.as_mut_ptr(), o.len())
}
pub fn encrypt_aad_into(a: u64, k: &[u8; 32], n: &[u8; 12], f: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_encrypt_aad(a, k.as_ptr(), n.as_ptr(), f.as_ptr(), f.len(), o.as_mut_ptr())
}
pub fn decrypt_aad_into(a: u64, k: &[u8; 32], n: &[u8; 12], f: &[u8], o: &mut [u8]) -> i64 {
    crate::crypto_decrypt_aad(a, k.as_ptr(), n.as_ptr(), f.as_ptr(), f.len(), o.as_mut_ptr())
}
