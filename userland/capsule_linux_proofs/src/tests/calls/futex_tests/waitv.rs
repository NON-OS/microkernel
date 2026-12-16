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

//! futex_waitv as it ships, through call/futex and guest/threads/futex.rs
//! over the host guest: parked on every word while each holds its value,
//! each word a waiter a wake counts, answered the place of the word a wake
//! names, and ended ETIMEDOUT at its deadline. What it refuses is in
//! waitv_refused.rs.

use crate::linux::abi::errno::{fail, EAGAIN, EINVAL, ETIMEDOUT};
use crate::linux::call::futex::{futex, futex_waitv};
use crate::linux::call::set_now;
use crate::linux::guest::futex_pick::{answers, place};
use crate::linux::guest::Guest;
use crate::linux::serve::{Answer, Family};
use nonos_libc::{set_gone, take_replies};

pub(super) const W: u64 = 0x1_0000;
/// The array of waiters, after three words and a timespec.
pub(super) const V: u64 = W + 0x20;
pub(super) const TS: u64 = W + 0x10;

/// A family whose guest holds words W, W+4 and W+8, each 0, and at V one
/// waiter for each `(val, word, flags)`.
pub(super) fn family(waiters: &[(u64, u64, u64)]) -> Family {
    set_gone(Vec::new());
    take_replies();
    set_now(1000, 0);
    let mut mem = vec![0u8; 0x20];
    for (val, word, flags) in waiters {
        mem.extend([val.to_le_bytes(), word.to_le_bytes(), flags.to_le_bytes()].concat());
    }
    Family { guests: vec![Guest { base: W, mem, ..Guest::default() }] }
}

pub(super) fn waitv(f: &mut Family, tid: u32, a: [u64; 6]) -> Option<i64> {
    match futex_waitv(&mut f.guests[0], tid, a) {
        Answer::Reply(v) => Some(v as i64),
        Answer::Park => None,
    }
}

fn wake(f: &mut Family, word: u64, count: u64) -> Option<u64> {
    match futex(&mut f.guests[0], 9, [word, 1, count, 0, 0, 0]) {
        Answer::Reply(v) => Some(v),
        Answer::Park => None,
    }
}

#[test]
fn a_wake_of_any_word_answers_its_place_and_ends_the_whole_wait() {
    let mut f = family(&[(0, W, 2), (0, W + 4, 2 | 128), (0, W + 8, 2)]);
    assert_eq!(waitv(&mut f, 1, [V, 3, 0, 0, 0, 0]), None);
    assert_eq!(f.guests[0].waits, [(1, W), (1, W + 4), (1, W + 8)]);
    assert_eq!(wake(&mut f, W + 8, 5), Some(1));
    assert_eq!(take_replies(), [(1, 2)], "the third word, so 2");
    assert!(f.guests[0].waits.is_empty(), "off every word at once");
    assert_eq!(wake(&mut f, W, 5), Some(0), "no one is left on the first");
}

#[test]
fn each_word_is_a_waiter_a_wake_counts_and_the_last_one_woken_is_the_answer() {
    let mut f = family(&[(0, W, 2), (0, W, 2)]);
    assert_eq!(waitv(&mut f, 1, [V, 2, 0, 0, 0, 0]), None);
    assert!(matches!(futex(&mut f.guests[0], 2, [W, 0, 0, 0, 0, 0]), Answer::Park));
    assert_eq!(wake(&mut f, W, 2), Some(2), "both waiters of thread 1, as Linux counts");
    assert_eq!(take_replies(), [(1, 1)], "once, with the place of the last one woken");
    assert_eq!(f.guests[0].waits, [(2, W)], "the plain waiter behind them sleeps on");
    assert_eq!((wake(&mut f, W, 9), take_replies()), (Some(1), vec![(2, 0)]), "a plain wait: 0");
    assert_eq!(waitv(&mut f, 1, [V, 2, 0, 0, 0, 0]), None);
    assert_eq!((wake(&mut f, W, 1), take_replies()), (Some(1), vec![(1, 0)]), "the first alone");
    assert!(f.guests[0].waits.is_empty(), "and it left the second with it");
}

#[test]
fn a_thread_that_has_gone_uses_none_of_the_count() {
    let mut f = family(&[(0, W, 2), (0, W, 2)]);
    assert_eq!(waitv(&mut f, 1, [V, 2, 0, 0, 0, 0]), None);
    assert!(matches!(futex(&mut f.guests[0], 2, [W, 0, 0, 0, 0, 0]), Answer::Park));
    set_gone(vec![1]);
    assert_eq!((wake(&mut f, W, 1), take_replies()), (Some(1), vec![(2, 0)]));
    assert!(f.guests[0].waits.is_empty());
    let waits = [(1, W), (2, W), (1, W + 4), (2, W + 8), (1, W + 8)];
    assert_eq!([0, 1, 2, 3, 4, 9].map(|at| place(&waits, at)), [0, 0, 1, 1, 2, 0]);
    assert_eq!(answers(&waits, &[0, 1, 4, 9]), [(1, 2, 2), (2, 0, 1)]);
}

#[test]
fn a_word_that_changed_is_eagain_and_parks_on_none() {
    let mut f = family(&[(0, W, 2), (1, W + 4, 2)]);
    assert_eq!(waitv(&mut f, 1, [V, 2, 0, 0, 0, 0]), Some(-EAGAIN));
    assert!(f.guests[0].waits.is_empty());
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, 0, 0, 0]), None, "the first alone still holds");
}

#[test]
fn the_deadline_is_absolute_on_the_clock_named() {
    let mut f = family(&[(0, W, 2)]);
    let spec = [1u64.to_le_bytes(), 2_000_000u64.to_le_bytes()].concat();
    f.guests[0].mem[0x10..0x20].copy_from_slice(&spec);
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, TS, 1, 0]), None, "1002 ms, monotonic");
    set_now(1001, 0);
    f.settle_futex();
    assert!(take_replies().is_empty());
    set_now(1002, 0);
    f.settle_futex();
    assert_eq!(take_replies(), [(1, fail(ETIMEDOUT))]);
    assert!(f.guests[0].waits.is_empty());
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, TS, 1, 0]), Some(-ETIMEDOUT), "already passed");
    assert_eq!(waitv(&mut f, 1, [V, 1, 0, TS, 4, 0]), Some(-EINVAL), "boottime");
}
