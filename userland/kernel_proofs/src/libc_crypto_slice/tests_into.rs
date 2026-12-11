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
//! the slice crypto calls of libc (crypto/slice.rs, crypto/slice_aead.rs),
//! The fixed-output forms pass the caller 32-byte arrays where the raw
//! wrappers took pointers, and return the result of the call unchanged.

use super::crypto::slice_into::*;
use super::syscall::*;

#[test]
fn each_array_goes_where_its_pointer_went() {
    let (data, key) = ([5u8; 9], [6u8; 4]);
    let (mut out, a, b) = ([0u8; 32], [1u8; 32], [2u8; 32]);
    answer(32);
    assert_eq!(keccak256_into(&data, &mut out), 32);
    assert_eq!(
        last(),
        (N_CRYPTO_KECCAK256, [data.as_ptr() as u64, 9, out.as_ptr() as u64, 32, 0, 0])
    );
    hmac_sha256_into(&key, &data, &mut out);
    assert_eq!(last().1, [key.as_ptr() as u64, 4, data.as_ptr() as u64, 9, out.as_ptr() as u64, 0]);
    x25519_public_into(&a, &mut out);
    assert_eq!(
        last(),
        (N_CRYPTO_X25519_PUBLIC, [a.as_ptr() as u64, out.as_ptr() as u64, 0, 0, 0, 0])
    );
    answer(-5);
    assert_eq!(x25519_shared_into(&a, &b, &mut out), -5);
    assert_eq!(last().1[..3], [a.as_ptr() as u64, b.as_ptr() as u64, out.as_ptr() as u64]);
    answer(0);
}
