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

//! futex_wake, futex_wait and futex_requeue: the futex2 forms, answered by
//! the same waits and wakes as the futex call. Their arguments are checked
//! in futex_op, which the host proofs hold.

use super::super::futex_op::{wait_args, waitv, wake_args, WAITV_LEN};
use super::super::futex_requeue::requeue;
use super::super::futex_time::deadline;
use super::wait::wait;
use crate::linux::abi::errno;
use crate::linux::guest::Guest;
use crate::linux::serve::Answer;

fn refused(e: i64) -> Answer {
    Answer::value(errno::fail(e))
}

/// `futex_wake(uaddr, mask, nr, flags)`: how many waiters it woke.
pub fn futex_wake(guest: &mut Guest, a: [u64; 6]) -> Answer {
    match wake_args(a[0], a[1], a[2], a[3]) {
        Ok((_, 0)) => Answer::value(errno::ok(0)),
        Ok((bits, count)) => Answer::value(errno::ok(guest.wake_bits(a[0], count, bits))),
        Err(e) => refused(e),
    }
}

/// `futex_wait(uaddr, val, mask, flags, timeout, clockid)`: parked while the
/// word holds val, until a wake whose mask meets its own or the absolute
/// deadline on the clock named.
pub fn futex_wait(guest: &mut Guest, tid: u32, a: [u64; 6]) -> Answer {
    match wait_args(a) {
        Ok((bits, clock)) => wait(guest, tid, a[0], a[1], bits, deadline(guest, a[4], clock, true)),
        Err(e) => refused(e),
    }
}

/// `futex_requeue(waiters, flags, nr_wake, nr_requeue)`: wake on the first
/// word while it holds its value, and move more waiters to the second.
pub fn futex_requeue(guest: &mut Guest, a: [u64; 6]) -> Answer {
    if a[1] != 0 || a[0] == 0 {
        return refused(errno::EINVAL);
    }
    let Some(both) = guest.read(a[0], 2 * WAITV_LEN) else {
        return refused(errno::EFAULT);
    };
    let (first, second) = both.split_at(WAITV_LEN);
    match (waitv(first), waitv(second)) {
        (Ok((val, from)), Ok((_, to))) => requeue(guest, [from, a[2], a[3], to], Some(val as u32)),
        (Err(e), _) | (_, Err(e)) => refused(e),
    }
}
