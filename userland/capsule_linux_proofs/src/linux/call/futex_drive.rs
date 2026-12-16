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

//! What Linux answers a futex call with, and does to its queue, for the
//! futex_calls fuzz target: the call decoded as do_futex decodes it
//! (futex_linux.rs), a WAIT parked only on a word that holds its value and
//! a deadline not yet passed, a WAKE, REQUEUE or WAKE_OP taking from the
//! queue (futex_queue.rs) and answering how many it woke and moved.

use alloc::vec::Vec;

use super::futex_linux::{linux_decode, linux_wake_count, linux_wake_op, EAGAIN, EINVAL};
use super::futex_op::{is_wake_op, Cmd};
use super::futex_queue::{Queue, Waiter};
use super::futex_time::deadline;
use crate::linux::abi::errno::{EFAULT, ETIMEDOUT};
use crate::linux::guest::futex_pick::MATCH_ANY;
use crate::linux::guest::Guest;

/// The answer of a call, None when parked, and the threads its wakes answer.
pub type Expect = (Option<i64>, Vec<u32>);

fn word(g: &Guest, at: u64) -> Option<u32> {
    g.read(at, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn reply(v: i64) -> Expect {
    (Some(v), Vec::new())
}

/// The millisecond the timeout of a wait falls due, from its timespec as Linux
/// reads it: relative to now, or absolute on the monotonic or wall clock.
fn due(g: &Guest, at: u64, absolute: bool, realtime: bool, now: (u64, u64)) -> u128 {
    let spec = g.read(at, 16).unwrap_or_default();
    let half = |i: usize| i64::from_le_bytes(spec[i..i + 8].try_into().unwrap()) as u128;
    let asked = half(0) * 1_000_000_000 + half(8);
    let (mono, wall) = (u128::from(now.0) * 1_000_000, u128::from(now.1) * 1_000_000);
    let ns = match (absolute, realtime) {
        (false, _) => mono + asked,
        (true, false) => asked,
        (true, true) => mono + asked.saturating_sub(wall),
    };
    ns.div_ceil(1_000_000)
}

/// The answer of Linux to thread `tid` futex(a), the queue `q` taken from as
/// it takes from its own; `now` is the monotonic and wall clock in ms.
pub fn expect(g: &Guest, q: &mut Queue, tid: u32, a: [u64; 6], now: (u64, u64)) -> Expect {
    let (uaddr, op, val, uaddr2, val3) = (a[0], a[1], a[2], a[4], a[5]);
    if is_wake_op(op) {
        return wake_op(g, q, a);
    }
    let cmd = match linux_decode(uaddr, op, uaddr2, val3) {
        Ok(cmd) => cmd,
        Err(e) => return reply(-e),
    };
    match cmd {
        Cmd::Wait { bits, absolute } => {
            let due = match deadline(g, a[3], op, absolute) {
                Err(v) => return reply(v as i64),
                Ok(None) => None,
                Ok(Some(_)) => Some(due(g, a[3], absolute, op & 256 != 0, now)),
            };
            match word(g, uaddr) {
                None => reply(-EFAULT),
                Some(seen) if u64::from(seen) != val as u32 as u64 => reply(-EAGAIN),
                _ if due.is_some_and(|d| d <= now.0.into()) => reply(-ETIMEDOUT),
                _ => {
                    q.waiters.push(Waiter { tid, word: uaddr, bits, due });
                    (None, Vec::new())
                }
            }
        }
        Cmd::Wake { bits } => {
            let woken = q.wake(uaddr, bits, linux_wake_count(val));
            (Some(woken.len() as i64), woken)
        }
        Cmd::Requeue { compare } => {
            let (nr_wake, nr_requeue) = (val as u32 as i32, a[3] as u32 as i32);
            if nr_wake < 0 || nr_requeue < 0 {
                return reply(-EINVAL);
            }
            match word(g, uaddr) {
                None if compare => return reply(-EFAULT),
                Some(seen) if compare && seen != val3 as u32 => return reply(-EAGAIN),
                _ => {}
            }
            let (woken, moved) = q.requeue(uaddr, uaddr2, nr_wake as u64, nr_requeue as u64);
            (Some((woken.len() as u64 + moved) as i64), woken)
        }
    }
}

/// FUTEX_WAKE_OP: both words' alignment, the operation, the second word
/// changed and read, then the wakes on the first and, if its old value
/// passes, the second. The word Linux leaves is the caller to check.
fn wake_op(g: &Guest, q: &mut Queue, a: [u64; 6]) -> Expect {
    if !a[0].is_multiple_of(4) || !a[4].is_multiple_of(4) {
        return reply(-EINVAL);
    }
    if let Err(e) = linux_wake_op(a[5], 0) {
        return reply(-e);
    }
    let Some(old) = word(g, a[4]) else { return reply(-EFAULT) };
    let (_, holds) = linux_wake_op(a[5], old).unwrap();
    let mut woken = q.wake(a[0], MATCH_ANY, linux_wake_count(a[2]));
    if holds {
        woken.extend(q.wake(a[4], MATCH_ANY, linux_wake_count(a[3])));
    }
    (Some(woken.len() as i64), woken)
}
