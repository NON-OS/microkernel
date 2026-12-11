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

//! futex_waitv, its arguments checked in the order Linux checks them: the
//! flags, then the count and the array, then the clock of a timeout, then
//! each waiter. Pure, so the host proofs hold every refusal.

use alloc::vec::Vec;

use super::futex2::{waitv, WAITV_LEN};
use crate::linux::abi::errno;

/// FUTEX_WAITV_MAX: the most words one call waits on.
const WAITV_MOST: u64 = 128;
const CLOCK_REALTIME: u64 = 0;
const CLOCK_MONOTONIC: u64 = 1;
/// What the futex call takes as FUTEX_CLOCK_REALTIME.
const ON_WALL_CLOCK: u64 = 256;

/// `futex_waitv(waiters, nr_futexes, flags, timeout, clockid)`: how many
/// waiters to read, and the clock bit the absolute deadline is read on.
/// The count and the flags are unsigned ints, the clock an int.
pub fn waitv_args(a: [u64; 6]) -> Result<(usize, u64), i64> {
    let [waiters, count, flags, timeout, clockid, _] = a;
    let count = u64::from(count as u32);
    if flags as u32 != 0 || count == 0 || count > WAITV_MOST || waiters == 0 {
        return Err(errno::EINVAL);
    }
    let clock = match (timeout, u64::from(clockid as u32)) {
        (0, _) | (_, CLOCK_MONOTONIC) => 0,
        (_, CLOCK_REALTIME) => ON_WALL_CLOCK,
        _ => return Err(errno::EINVAL),
    };
    Ok((count as usize, clock))
}

/// The array of waiters, each its value and its word, in the order given;
/// the first one Linux refuses refuses the call.
pub fn waitv_words(bytes: &[u8]) -> Result<Vec<(u64, u64)>, i64> {
    bytes.chunks(WAITV_LEN).map(waitv).collect()
}
