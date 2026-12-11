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

    pub(super) fn verify(
        sig: *const u8,
        siglen: usize,
        msg: *const u8,
        msglen: usize,
        pk: *const u8,
    ) -> i32 {
        unsafe { ffi::verify(sig, siglen, msg, msglen, pk) }
    }
}

pub(super) fn verify(
    sig: *const u8,
    siglen: usize,
    msg: *const u8,
    msglen: usize,
    pk: *const u8,
) -> i32 {
    dedicated::verify(sig, siglen, msg, msglen, pk)
}
