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

//! One step of the futex_calls fuzz target: a futex call from any thread
//! with any arguments, made through the call as it ships and held to what
//! Linux answers and wakes (futex_drive.rs, futex_queue.rs).

use alloc::vec::Vec;

use super::futex::futex;
use super::futex_drive::expect;
use super::futex_linux::linux_wake_op;
use super::futex_op::is_wake_op;
use super::futex_queue::Queue;
use crate::linux::guest::Guest;
use crate::linux::serve::Answer;
use nonos_libc::take_replies;

/// Where the eight futex words of the guest lie, and its timespec after them.
pub const BASE: u64 = 0x10000;
pub const TS: u64 = BASE + 0x40;
const OPS: [u64; 7] = [0, 9, 1, 10, 3, 4, 5];

/// The u32 at `at` in `c`.
pub fn u32_at(c: &[u8], at: usize) -> u64 {
    u64::from(u32::from_le_bytes(c[at..at + 4].try_into().unwrap()))
}

fn addr(b: u8) -> u64 {
    match b >> 4 {
        13 => BASE + 4 * u64::from(b & 7) + 2,
        14 => BASE + 0x1000,
        _ => BASE + 4 * u64::from(b & 7),
    }
}

fn word(g: &Guest, at: u64) -> u64 {
    g.read(at, 4).map_or(0, |b| u64::from(u32::from_le_bytes(b.try_into().unwrap())))
}

/// Thread c[1] % 8 + 1, unless it is parked or gone, calls futex with
/// arguments from `c` (twelve bytes).
pub fn call(g: &mut Guest, q: &mut Queue, c: &[u8], now: (u64, u64)) {
    let tid = 1 + u32::from(c[1] % 8);
    if q.waiters.iter().any(|w| w.tid == tid) || q.gone.contains(&tid) {
        return;
    }
    let flags = u64::from(c[2] & 0x10) << 3 | u64::from(c[2] & 0x20) << 3;
    let op = OPS.get(usize::from(c[2] % 8)).map_or(u32_at(c, 8), |o| o | flags);
    let (uaddr, uaddr2) = (addr(c[3]), addr(c[4]));
    let any = [word(g, uaddr), u64::from(c[6]), u32_at(c, 6), u64::MAX];
    let val = any[usize::from(c[5] % 4)];
    let a3 = [0, TS, u64::from(c[8]), u64::from(u32::MAX), BASE + 0x1000][usize::from(c[7] % 5)];
    let val3 = [word(g, uaddr), u32_at(c, 8), 1 << (c[10] & 31)][usize::from(c[9] % 3)];
    let a = [uaddr, op, val, a3, uaddr2, val3];
    let old2 = word(g, uaddr2);
    let (want, woken) = expect(g, q, tid, a, now);
    let got = futex(g, tid, a);
    let answers: Vec<(u32, u64)> = woken.iter().map(|t| (*t, 0)).collect();
    assert_eq!(take_replies(), answers, "woke other than Linux's queue, op {op:#x}");
    match (want, got) {
        (None, Answer::Park) => {}
        (Some(v), Answer::Reply(r)) => assert_eq!(r as i64, v, "answered unlike Linux, {a:x?}"),
        (w, _) => panic!("{w:?} where Linux parks or answers otherwise, {a:x?}"),
    }
    if is_wake_op(op) && want.is_some_and(|v| v >= 0) {
        let new = linux_wake_op(val3, old2 as u32).unwrap().0;
        assert_eq!(word(g, uaddr2), u64::from(new), "WAKE_OP left the word unlike Linux");
    }
}
