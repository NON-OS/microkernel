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

//! futex_wake, futex_wait and futex_requeue refuse as Linux does: a size
//! other than 32 bits, an unknown flag, a value or mask past 32 bits, a zero
//! mask, a word off its boundary and an unknown clock are EINVAL; a zero
//! count wakes none.

use crate::linux::call::futex_op::{wait_args, waitv, wake_args, WAITV_LEN};

const EINVAL: i64 = 22;
const EFAULT: i64 = 14;
const U32: u64 = 2;
const PRIVATE: u64 = 128;
const W: u64 = 0x1000;

#[test]
fn a_wake_takes_its_mask_and_count() {
    assert_eq!(wake_args(W, 0b101, 3, U32), Ok((0b101, 3)));
    assert_eq!(wake_args(W, u32::MAX as u64, 1, U32 | PRIVATE), Ok((u32::MAX, 1)));
    assert_eq!(wake_args(W, 1, 0, U32), Ok((1, 0)), "a zero count wakes none");
    assert_eq!(
        wake_args(W, 1, (-5i32) as u32 as u64, U32),
        Ok((1, 1)),
        "a negative count wakes one"
    );
}

#[test]
fn a_wake_refuses_what_linux_refuses() {
    for size in [0, 1, 3] {
        assert_eq!(wake_args(W, 1, 1, size), Err(EINVAL), "size {size}");
    }
    assert_eq!(wake_args(W, 1, 1, U32 | 4), Err(EINVAL), "FUTEX2_NUMA");
    assert_eq!(wake_args(W, 1, 1, U32 | 0x100), Err(EINVAL));
    assert_eq!(wake_args(W, 1 << 32, 1, U32), Err(EINVAL), "a mask past 32 bits");
    assert_eq!(wake_args(W, 0, 1, U32), Err(EINVAL), "a zero mask");
    assert_eq!(wake_args(W + 2, 1, 1, U32), Err(EINVAL), "a word off its boundary");
}

#[test]
fn a_wait_takes_its_clock_only_with_a_timeout() {
    assert_eq!(wait_args([W, 7, 1, U32, 0, 99]), Ok((1, 0)), "no timeout, no clock read");
    assert_eq!(wait_args([W, 7, 1, U32, 0x2000, 1]), Ok((1, 0)), "monotonic");
    assert_eq!(wait_args([W, 7, 1, U32, 0x2000, 0]), Ok((1, 256)), "realtime");
    assert_eq!(wait_args([W, 7, 1, U32, 0x2000, 4]), Err(EINVAL), "boottime");
}

#[test]
fn a_wait_refuses_what_linux_refuses() {
    assert_eq!(wait_args([W, 1 << 32, 1, U32, 0, 1]), Err(EINVAL), "a value past 32 bits");
    assert_eq!(wait_args([W, 1, 1 << 40, U32, 0, 1]), Err(EINVAL), "a mask past 32 bits");
    assert_eq!(wait_args([W, 1, 0, U32, 0, 1]), Err(EINVAL), "a zero mask");
    assert_eq!(wait_args([W, 1, 1, 3, 0, 1]), Err(EINVAL), "64-bit words");
    assert_eq!(wait_args([W + 1, 1, 1, U32, 0, 1]), Err(EINVAL), "a word off its boundary");
}

fn one(val: u64, uaddr: u64, flags: u32, reserved: u32) -> Vec<u8> {
    let mut b = Vec::with_capacity(WAITV_LEN);
    b.extend_from_slice(&val.to_le_bytes());
    b.extend_from_slice(&uaddr.to_le_bytes());
    b.extend_from_slice(&flags.to_le_bytes());
    b.extend_from_slice(&reserved.to_le_bytes());
    b
}

#[test]
fn a_requeue_reads_each_waiter_as_linux_does() {
    assert_eq!(waitv(&one(9, W, 2, 0)), Ok((9, W)));
    assert_eq!(waitv(&one(9, W, 2 | 128, 0)), Ok((9, W)));
    assert_eq!(waitv(&one(9, W, 2, 1)), Err(EINVAL), "the reserved word set");
    assert_eq!(waitv(&one(9, W, 0, 0)), Err(EINVAL), "8-bit words");
    assert_eq!(waitv(&one(1 << 33, W, 2, 0)), Err(EINVAL), "a value past 32 bits");
    assert_eq!(waitv(&one(9, W + 2, 2, 0)), Err(EINVAL), "a word off its boundary");
    assert_eq!(waitv(&one(9, W, 2, 0)[..20]), Err(EFAULT), "cut short");
}
