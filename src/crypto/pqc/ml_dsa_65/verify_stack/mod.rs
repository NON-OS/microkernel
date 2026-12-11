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

//! Runs PQClean ML-DSA-65 verify, which needs about 57 KiB of stack,
//! on a dedicated stack with per-architecture switches, or directly in
//! `std` and other builds.

use super::constants::PUBLICKEY_BYTES;
use super::ffi;

// The verify of PQClean keeps its matrix and vectors on the stack: 57,648 bytes
// at its deepest under QEMU on aarch64, more than a kernel stack has to give.
// In the kernel it runs on a stack of its own, one call at a time, with
// interrupts off.
#[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(feature = "std")))]
mod dedicated;

// The switch onto that stack, one for each architecture.
#[cfg(all(target_arch = "aarch64", not(feature = "std")))]
mod aarch64;
#[cfg(all(target_arch = "x86_64", not(feature = "std")))]
mod x86_64;

#[cfg(any(not(any(target_arch = "x86_64", target_arch = "aarch64")), feature = "std"))]
mod dedicated {
    use super::ffi;

    use super::PUBLICKEY_BYTES;

    pub(super) fn verify(sig: &[u8], msg: &[u8], pk: &[u8; PUBLICKEY_BYTES]) -> i32 {
        // SAFETY: each pointer is a live borrow of its slice, read for
        // exactly its length (the key for PUBLICKEY_BYTES, its type).
        unsafe { ffi::verify(sig.as_ptr(), sig.len(), msg.as_ptr(), msg.len(), pk.as_ptr()) }
    }
}

/// PQClean verify of `sig` over `msg` under `pk`: 0 when it holds.
pub(super) fn verify(sig: &[u8], msg: &[u8], pk: &[u8; PUBLICKEY_BYTES]) -> i32 {
    dedicated::verify(sig, msg, pk)
}
