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

//! futex_waitv: one thread parked on up to 128 words at once, woken by a
//! wake of any of them and answered the place of that word in its array.
//! Its arguments are checked in futex_op, which the host proofs hold.

use super::super::futex_op::{waitv_args, waitv_words, WAITV_LEN};
use super::super::futex_time::deadline;
use super::wait::{holds, park};
use crate::linux::abi::errno;
use crate::linux::guest::futex_pick::MATCH_ANY;
use crate::linux::guest::Guest;
use crate::linux::serve::Answer;

/// `futex_waitv(waiters, nr_futexes, flags, timeout, clockid)`: parked
/// while every word holds its value, until a wake of one of them or the
/// absolute deadline on the clock named. EAGAIN when a word already holds
/// another value, as Linux answers before it sleeps on any.
pub fn futex_waitv(guest: &mut Guest, tid: u32, a: [u64; 6]) -> Answer {
    match asked(guest, a) {
        Ok((words, until)) => park(guest, tid, &words, MATCH_ANY, until),
        Err(e) => Answer::value(e),
    }
}

/// The words to park on and the deadline, or the errno that refuses the
/// call, in the order Linux finds them.
fn asked(guest: &Guest, a: [u64; 6]) -> Result<(alloc::vec::Vec<u64>, Option<u64>), u64> {
    let (count, clock) = waitv_args(a).map_err(errno::fail)?;
    let until = deadline(guest, a[3], clock, true)?;
    let raw = guest.read(a[0], count * WAITV_LEN).ok_or(errno::fail(errno::EFAULT))?;
    let waiters = waitv_words(&raw).map_err(errno::fail)?;
    for &(val, uaddr) in &waiters {
        holds(guest, uaddr, val).map_err(errno::fail)?;
    }
    Ok((waiters.into_iter().map(|(_, uaddr)| uaddr).collect(), until))
}
