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

//! What futex_waitv refuses, in the order Linux refuses it: the flags,
//! the count and the array, the clock and the timeout, then the array read
//! and each waiter, the key of every one before the value of any.

use super::waitv::{family, waitv, TS, V, W};
use crate::linux::abi::errno::{EAGAIN, EFAULT, EINVAL};
use crate::linux::call::futex_op::waitv_args;
use nonos_libc::take_replies;

#[test]
fn the_arguments_are_refused_before_anything_is_read() {
    let mut f = family(&[(0, W, 2)]);
    assert_eq!(waitv(&mut f, 1, [V, 1, 1, 0, 0, 0]), Some(-EINVAL), "flags, all else sound");
    assert_eq!(waitv(&mut f, 1, [V, 1, 1 << 31, 0, 0, 0]), Some(-EINVAL), "any flag");
    assert_eq!(waitv(&mut f, 1, [V, 0, 0, 0, 0, 0]), Some(-EINVAL), "no waiter");
    assert_eq!(waitv(&mut f, 1, [V, 129, 0, 0, 0, 0]), Some(-EINVAL), "past FUTEX_WAITV_MAX");
    assert_eq!(waitv(&mut f, 1, [0, 1, 0, 0, 0, 0]), Some(-EINVAL), "no array");
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, TS, 4, 0]), Some(-EINVAL), "boottime");
    assert!(f.guests[0].waits.is_empty() && take_replies().is_empty());
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, 0, 0, 0]), None, "and with none of them it parks");
    assert_eq!(waitv_args([V, 128, 0, 0, 9, 0]), Ok((128, 0)), "no timeout, no clock");
    assert_eq!(waitv_args([V, 1, 0, TS, 0, 0]), Ok((1, 256)), "the wall clock");
}

#[test]
fn the_timeout_is_read_before_the_array() {
    let mut f = family(&[(0, W, 2)]);
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, 8, 1, 0]), Some(-EFAULT), "the timeout");
    assert_eq!(waitv(&mut f, 1, [V, 5, 0, 0, 0, 0]), Some(-EFAULT), "the array, cut short");
    /* A second past its billionth nanosecond, and an array out of reach. */
    let spec = [1u64.to_le_bytes(), 1_000_000_000u64.to_le_bytes()].concat();
    f.guests[0].mem[0x10..0x20].copy_from_slice(&spec);
    assert_eq!(waitv(&mut f, 1, [8, 1, 0, TS, 1, 0]), Some(-EINVAL), "the timeout first");
    assert_eq!(waitv(&mut f, 1, [8, 1, 0, 0, 1, 0]), Some(-EFAULT), "then the array");
}

#[test]
fn every_waiter_is_checked_before_the_value_of_any() {
    let far = W + 0x4000;
    let mut f = family(&[(0, W, 2), (0, W + 4, 0), (0, W + 6, 2), (0, far, 2), (1, W, 2)]);
    assert_eq!(waitv(&mut f, 1, [V, 2, 0, 0, 0, 0]), Some(-EINVAL), "8-bit words");
    assert_eq!(waitv(&mut f, 1, [V + 48, 1, 0, 0, 0, 0]), Some(-EINVAL), "off its boundary");
    assert_eq!(waitv(&mut f, 1, [V + 72, 1, 0, 0, 0, 0]), Some(-EFAULT), "a word out of reach");
    assert_eq!(waitv(&mut f, 1, [V + 96, 1, 0, 0, 0, 0]), Some(-EAGAIN), "a changed word");
    /* The changed word ahead of the one off its boundary: still EINVAL, the
     * key of every waiter is taken before any value is compared. */
    let two = [1u64, W, 2, 0, W + 6, 2].map(u64::to_le_bytes).concat();
    f.guests[0].mem[0x20..0x50].copy_from_slice(&two);
    assert_eq!(waitv(&mut f, 1, [V, 2, 0, 0, 0, 0]), Some(-EINVAL));
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, 0, 0, 0]), Some(-EAGAIN), "alone it is EAGAIN");
    assert!(f.guests[0].waits.is_empty() && take_replies().is_empty());
}
