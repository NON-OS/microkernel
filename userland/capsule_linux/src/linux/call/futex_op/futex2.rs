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

//! The futex2 calls futex_wake, futex_wait and futex_requeue, their
//! arguments checked as Linux checks them before any word is read. Only
//! the 32-bit size is served, as on Linux, and a flag outside the size and
//! private bits is EINVAL. Pure, so the host proofs hold every refusal.

use crate::linux::abi::errno;

const SIZE_MASK: u64 = 0x3;
const SIZE_U32: u64 = 0x2;
const PRIVATE: u64 = 128;
const CLOCK_REALTIME: u64 = 0;
const CLOCK_MONOTONIC: u64 = 1;
/// What the futex call takes as FUTEX_CLOCK_REALTIME.
const ON_WALL_CLOCK: u64 = 256;
/// One struct futex_waitv: val, uaddr, flags, a reserved word.
pub const WAITV_LEN: usize = 24;

fn size_32(flags: u64) -> Result<(), i64> {
    match flags & !(SIZE_MASK | PRIVATE) == 0 && flags & SIZE_MASK == SIZE_U32 {
        true => Ok(()),
        false => Err(errno::EINVAL),
    }
}

/// A value or mask must fit the 32-bit word.
fn fits(v: u64) -> Result<(), i64> {
    match v >> 32 {
        0 => Ok(()),
        _ => Err(errno::EINVAL),
    }
}

fn word_at(uaddr: u64) -> Result<(), i64> {
    match uaddr.is_multiple_of(4) {
        true => Ok(()),
        false => Err(errno::EINVAL),
    }
}

/// `futex_wake(uaddr, mask, nr, flags)`: the bitset and how many to wake.
/// A zero count wakes none, the strict rule of futex2.
pub fn wake_args(uaddr: u64, mask: u64, nr: u64, flags: u64) -> Result<(u32, u64), i64> {
    size_32(flags)?;
    fits(mask)?;
    if mask == 0 {
        return Err(errno::EINVAL);
    }
    word_at(uaddr)?;
    let count = match nr as u32 as i32 {
        0 => 0,
        n => super::wake_count(n as u32 as u64),
    };
    Ok((mask as u32, count))
}

/// `futex_wait(uaddr, val, mask, flags, timeout, clockid)`: the bitset, and
/// the clock bit its absolute deadline is read on.
pub fn wait_args(a: [u64; 6]) -> Result<(u32, u64), i64> {
    let [uaddr, val, mask, flags, timeout, clockid] = a;
    size_32(flags)?;
    fits(val)?;
    fits(mask)?;
    let clock = match (timeout, clockid) {
        (0, _) | (_, CLOCK_MONOTONIC) => 0,
        (_, CLOCK_REALTIME) => ON_WALL_CLOCK,
        _ => return Err(errno::EINVAL),
    };
    if mask == 0 {
        return Err(errno::EINVAL);
    }
    word_at(uaddr)?;
    Ok((mask as u32, clock))
}

/// One futex_waitv of futex_requeue: its value and word, or EINVAL for bad
/// flags, a reserved word not zero, a value past 32 bits or a word off its
/// four-byte boundary.
pub fn waitv(bytes: &[u8]) -> Result<(u64, u64), i64> {
    let at = |i: usize| bytes.get(i..i + 8).and_then(|b| b.try_into().ok()).map(u64::from_le_bytes);
    let (Some(val), Some(uaddr), Some(tail)) = (at(0), at(8), at(16)) else {
        return Err(errno::EFAULT);
    };
    if tail >> 32 != 0 {
        return Err(errno::EINVAL);
    }
    size_32(tail & 0xFFFF_FFFF)?;
    fits(val)?;
    word_at(uaddr)?;
    Ok((val, uaddr))
}
