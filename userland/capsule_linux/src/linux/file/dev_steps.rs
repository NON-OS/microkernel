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
//! A device read in steps. Pure, and proven on the host
//! (capsule_linux_proofs linux::file::dev_steps).
//!
//! The random devices asked the kernel for up to 1 MiB in one call, and its
//! CryptoRandom answers EINVAL past 4096 bytes, so every read of more than
//! that returned 0, end of file, with nothing written (NKA-2026-118). A
//! random device now takes at most KERNEL_RANDOM_MAX bytes a step, and a
//! generator that fails before any byte is copied is an error, never end of
//! file.

use alloc::vec::Vec;

/// The most bytes the CryptoRandom of the kernel hands one call.
pub const KERNEL_RANDOM_MAX: u64 = 4096;

/// Why a read stopped short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The buffer of the guest would not take the bytes.
    Fault,
    /// The random generator gave none.
    Generator,
}

/// Read `want` bytes in steps of at most `step`: `fill(n)` gives a step
/// bytes or None when the generator fails, and `put(at, bytes)` copies them
/// to the guest, false on a fault. The bytes done, and why it stopped short.
pub fn read_steps(
    want: u64,
    step: u64,
    mut fill: impl FnMut(usize) -> Option<Vec<u8>>,
    mut put: impl FnMut(u64, &[u8]) -> bool,
) -> (u64, Option<Stop>) {
    let mut done = 0;
    while done < want {
        let take = (want - done).min(step.max(1)) as usize;
        let Some(bytes) = fill(take) else { return (done, Some(Stop::Generator)) };
        if !put(done, &bytes) {
            return (done, Some(Stop::Fault));
        }
        done += take as u64;
    }
    (done, None)
}
