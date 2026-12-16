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

//! The futex call as it ships, through call/futex, guest/threads/futex.rs
//! and serve/family_futex.rs over the host guest: a wait parks only on a
//! word holding its value, a wake answers only a waiter it shares a bit
//! with, a timeout ends a wait once its deadline has passed, and
//! FUTEX_WAKE_OP refuses a misaligned word EINVAL whatever its operation,
//! as Linux takes both words' keys before it reads the operation.

use crate::linux::abi::errno::{fail, EAGAIN, EINVAL, ENOSYS, ETIMEDOUT};
use crate::linux::call::{futex::futex, set_now};
use crate::linux::guest::Guest;
use crate::linux::serve::{Answer, Family};
use nonos_libc::{set_gone, take_replies};

const W: u64 = 0x1_0000;
const TS: u64 = W + 0x10;
const WAIT: u64 = 0;
const WAKE: u64 = 1;
const WAKE_OP: u64 = 5;
const WAIT_BITSET: u64 = 9;
const WAKE_BITSET: u64 = 10;

fn family() -> Family {
    set_gone(Vec::new());
    take_replies();
    set_now(1000, 0);
    Family { guests: vec![Guest { base: W, mem: vec![0; 0x20], ..Guest::default() }] }
}

fn call(f: &mut Family, tid: u32, a: [u64; 6]) -> Option<i64> {
    match futex(&mut f.guests[0], tid, a) {
        Answer::Reply(v) => Some(v as i64),
        Answer::Park => None,
    }
}

#[test]
fn a_wait_parks_on_its_value_alone_and_a_wake_answers_it() {
    let mut f = family();
    assert_eq!(call(&mut f, 1, [W, WAIT, 1, 0, 0, 0]), Some(-EAGAIN), "the word is 0");
    assert_eq!(call(&mut f, 1, [W, WAIT, 0, 0, 0, 0]), None);
    assert_eq!(call(&mut f, 2, [W, WAIT_BITSET, 0, 0, 0, 0b10]), None);
    assert_eq!(call(&mut f, 3, [W, WAKE_BITSET, 9, 0, 0, 0b01]), Some(1), "thread 1 alone");
    assert_eq!(take_replies(), [(1, 0)]);
    assert_eq!(call(&mut f, 3, [W, WAKE, 0, 0, 0, 0]), Some(1), "a count of 0 wakes one");
    assert_eq!(take_replies(), [(2, 0)]);
    assert!(f.guests[0].waits.is_empty() && f.guests[0].futex_bits.is_empty());
}

#[test]
fn a_timeout_ends_the_wait_at_its_deadline_not_before() {
    let mut f = family();
    let spec = [0u64.to_le_bytes(), 1_500_000u64.to_le_bytes()].concat();
    f.guests[0].mem[0x10..0x20].copy_from_slice(&spec);
    assert_eq!(call(&mut f, 1, [W, WAIT, 0, TS, 0, 0]), None, "1.5 ms from 1000 ms");
    set_now(1001, 0);
    f.settle_futex();
    assert!(take_replies().is_empty(), "1001 ms is before the deadline");
    set_now(1002, 0);
    f.settle_futex();
    assert_eq!(take_replies(), [(1, fail(ETIMEDOUT))]);
    assert!(f.guests[0].waits.is_empty() && f.guests[0].futex_until.is_empty());
}

#[test]
fn wake_op_refuses_a_misaligned_word_before_its_operation() {
    let mut f = family();
    let unknown = 0xd000_0000; /* op 5 with the shift flag: no operation Linux has */
    assert_eq!(call(&mut f, 1, [W + 2, WAKE_OP, 1, 1, W + 4, unknown]), Some(-EINVAL));
    assert_eq!(call(&mut f, 1, [W, WAKE_OP, 1, 1, W + 6, unknown]), Some(-EINVAL));
    assert_eq!(call(&mut f, 1, [W, WAKE_OP, 1, 1, W + 4, unknown]), Some(-ENOSYS));
}
