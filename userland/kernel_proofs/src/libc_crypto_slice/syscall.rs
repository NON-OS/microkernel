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
//! The stand-in: every call recorded with the lengths the kernel would be
//! given, numbered only so the tests can tell the calls apart.

use std::cell::RefCell;

pub const N_CRYPTO_HASH: i64 = 1;
pub const N_CRYPTO_RANDOM: i64 = 2;
pub const N_CRYPTO_KECCAK256: i64 = 3;
pub const N_CRYPTO_HMAC_SHA256: i64 = 4;
pub const N_CRYPTO_HKDF_SHA256: i64 = 5;
pub const N_CRYPTO_X25519_PUBLIC: i64 = 6;
pub const N_CRYPTO_X25519_SHARED: i64 = 7;
pub const N_CRYPTO_ENCRYPT: i64 = 8;
pub const N_CRYPTO_DECRYPT: i64 = 9;
pub const N_CRYPTO_ENCRYPT_AAD: i64 = 10;
pub const N_CRYPTO_DECRYPT_AAD: i64 = 11;

thread_local! {
    pub static SEEN: RefCell<Vec<(i64, [u64; 6])>> = const { RefCell::new(Vec::new()) };
    pub static ANSWER: RefCell<i64> = const { RefCell::new(0) };
}

/// # Safety
///
/// None: the stand-in only records its arguments.
pub unsafe fn call_raw(num: i64, args: [u64; 6]) -> i64 {
    SEEN.with(|s| s.borrow_mut().push((num, args)));
    ANSWER.with(|a| *a.borrow())
}

pub fn calls() -> usize {
    SEEN.with(|s| s.borrow().len())
}

pub fn last() -> (i64, [u64; 6]) {
    SEEN.with(|s| *s.borrow().last().expect("a call"))
}

pub fn answer(rc: i64) {
    ANSWER.with(|a| *a.borrow_mut() = rc);
}
