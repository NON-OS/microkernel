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

//! The round-robin interval a guest is told: the slice of the kernel
//! scheduler, DEFAULT_TIME_SLICE of 10 ticks at TICK_HZ 100, so 100 ms
//! (docs/kernel/scheduler-and-smp.md). Pure, so the host proofs hold it.

/// The slice in nanoseconds.
pub const SLICE_NS: u64 = 100_000_000;

/// The `struct timespec` sched_rr_get_interval writes: seconds, then
/// nanoseconds, each a little-endian 64-bit word.
pub fn timespec() -> [u8; 16] {
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&(SLICE_NS / 1_000_000_000).to_le_bytes());
    b[8..].copy_from_slice(&(SLICE_NS % 1_000_000_000).to_le_bytes());
    b
}
