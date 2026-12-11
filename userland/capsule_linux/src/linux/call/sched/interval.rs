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

//! sched_rr_get_interval, as Linux answers it for the caller or one of its
//! own threads: the time slice the scheduler gives it.

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

use super::interval_value::timespec;
use super::policy::own;

pub fn sched_rr_get_interval(guest: &Guest, pid: u64, out: u64) -> u64 {
    if !own(guest, pid) {
        return errno::fail(errno::ESRCH);
    }
    match guest.write(out, &timespec()) {
        n if n < 0 => errno::fail(errno::EFAULT),
        _ => errno::ok(0),
    }
}
