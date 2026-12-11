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

//! Where a pid crosses between a guest and the kernel.
//!
//! Every call that takes a pid is rewritten before it is answered, and every
//! call that returns one is rewritten after, so no handler sees a guest
//! number and no guest sees those of a kernel.

use nonos_libc::ForeignFrame;

use crate::linux::abi::{errno, nr, nr_path as np, nr_sig as ns};
use crate::linux::call::pidfd::open_rule::names_a_pid;

use super::pid_ns::PidNs;

/// The frame with its pid arguments in kernel terms. A guest naming a process
/// outside its family is answered here, with the errno Linux would give.
pub fn frame_in(ns: &PidNs, frame: &ForeignFrame) -> Option<ForeignFrame> {
    let mut a = frame.args();
    if let Err(refused) = args_in(ns, frame.nr, &mut a) {
        let _ = nonos_libc::mk_foreign_reply(frame.pid, refused);
        return None;
    }
    let [arg0, arg1, arg2, arg3, arg4, arg5] = a;
    Some(ForeignFrame { arg0, arg1, arg2, arg3, arg4, arg5, ..*frame })
}

fn args_in(ns: &PidNs, call: u64, a: &mut [u64; 6]) -> Result<(), u64> {
    let (slots, missing): (&[usize], i64) = match call {
        nr::WAIT4 => (&[0], errno::ECHILD),
        /* waitid names a pid or a group only for P_PID and P_PGID. */
        ns::WAITID if matches!(a[0], 1 | 2) && a[1] != 0 => (&[1], errno::ECHILD),
        ns::RT_SIGQUEUEINFO => (&[0], errno::ESRCH),
        ns::PIDFD_OPEN if names_a_pid(a[0] as i32, a[1] as u32) => (&[0], errno::ESRCH),
        np::KILL | np::TKILL | np::GETPGID | np::GETSID => (&[0], errno::ESRCH),
        // The thread group, then the thread: both are numbers the guest was given.
        np::TGKILL | ns::RT_TGSIGQUEUEINFO => (&[0, 1], errno::ESRCH),
        nr::SCHED_SETPARAM
        | nr::SCHED_GETPARAM
        | nr::SCHED_SETSCHEDULER
        | nr::SCHED_GETSCHEDULER
        | nr::SCHED_SETAFFINITY
        | nr::SCHED_GETAFFINITY => (&[0], errno::ESRCH),
        // The process whose pages are asked about.
        nr::MOVE_PAGES | nr::MIGRATE_PAGES => (&[0], errno::ESRCH),
        np::SETPGID => (&[0, 1], errno::ESRCH),
        _ => return Ok(()),
    };
    for &i in slots {
        a[i] = one_in(ns, a[i]).ok_or(errno::fail(missing))?;
    }
    Ok(())
}

/// 0 and -1 mean the caller or everyone; a negative below that is a group,
/// named by the pid of its leader.
fn one_in(ns: &PidNs, v: u64) -> Option<u64> {
    match v as i64 {
        -1..=0 => Some(v),
        g if g < 0 => {
            ns.inward(u32::try_from(g.checked_neg()?).ok()?).map(|k| -i64::from(k) as u64)
        }
        g => ns.inward(u32::try_from(g).ok()?).map(u64::from),
    }
}
