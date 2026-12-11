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

//! Who the guest is, what group it is in, and what time it thinks it is.

use crate::linux::abi::{errno, nr, nr_path as np};
use crate::linux::call;
use crate::linux::guest::Guest;

pub fn proc_ops(guest: &mut Guest, nr: u64, a: [u64; 6]) -> Option<u64> {
    Some(match nr {
        np::KILL | np::TKILL => call::kill(guest, a[0], a[1]),
        np::TGKILL => call::kill(guest, a[1], a[2]),
        np::GETPPID => call::getppid(guest),
        np::SETPGID => call::setpgid(guest, a[0], a[1]),
        np::GETPGRP | np::GETPGID => call::getpgid(guest),
        np::SETSID => call::setsid(guest),
        np::GETSID => call::getsid(guest),
        np::SETUID | np::SETGID => call::setuid(a[0]),
        np::TIME => call::time(guest, a[0]),
        np::GETTIMEOFDAY => call::gettimeofday(guest, a[0]),
        np::ADJTIMEX => call::adjtimex(guest, a),
        np::CLOCK_ADJTIME => call::clock_adjtime(guest, a),
        nr::CLOCK_GETRES => call::clock_getres(guest, a[0], a[1]),
        // A guest yielding is the personality yielding: one slot.
        np::SCHED_YIELD => {
            nonos_libc::mk_yield();
            errno::ok(0)
        }
        nr::SCHED_GETSCHEDULER => call::sched_getscheduler(guest, a[0]),
        nr::SCHED_SETSCHEDULER => call::sched_setscheduler(guest, a[0], a[1], a[2]),
        nr::SCHED_GETPARAM => call::sched_getparam(guest, a[0], a[1]),
        nr::SCHED_SETPARAM => call::sched_setparam(guest, a[0], a[1]),
        nr::SCHED_GET_PRIORITY_MAX => call::priority_bound(a[0], true),
        nr::SCHED_GET_PRIORITY_MIN => call::priority_bound(a[0], false),
        nr::SCHED_RR_GET_INTERVAL => call::sched_rr_get_interval(guest, a[0], a[1]),
        nr::SCHED_SETAFFINITY => call::sched_setaffinity(guest, a[0], a[1], a[2]),
        nr::SCHED_SETATTR => call::sched_setattr(guest, a[0], a[1], a[2]),
        nr::SCHED_GETATTR => call::sched_getattr(guest, a[0], a[1], a[2], a[3]),
        nr::IOPRIO_GET => call::ioprio_get(guest, a[0], a[1]),
        nr::IOPRIO_SET => call::ioprio_set(guest, a[0], a[1], a[2]),
        nr::GETPID => errno::ok(guest.pid as u64),
        nr::GETUID | nr::GETEUID | nr::GETGID | nr::GETEGID => errno::ok(0),
        nr::CLOCK_GETTIME => call::clock_gettime(guest, a[0], a[1]),
        _ => return None,
    })
}
