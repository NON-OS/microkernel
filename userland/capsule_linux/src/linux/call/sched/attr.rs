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
//! sched_setattr and sched_getattr: the policy is SCHED_OTHER as the other
//! scheduler calls report it, and the nice value is the one setpriority
//! keeps (call/process/ids/nice.rs).

use crate::linux::abi::errno;
use crate::linux::call::{keep_nice, nice_by_pid};
use crate::linux::guest::Guest;

use super::attr_word::{decode, encode, judge, size, Bad, VER0, VER1};

fn fail(bad: Bad) -> u64 {
    errno::fail(match bad {
        Bad::Big => errno::E2BIG,
        Bad::Invalid => errno::EINVAL,
        Bad::Privilege => errno::EPERM,
        Bad::Unsupported => errno::EOPNOTSUPP,
    })
}

pub fn sched_setattr(guest: &Guest, pid: u64, attr: u64, flags: u64) -> u64 {
    if attr == 0 || (pid as i64) < 0 || flags != 0 {
        return errno::fail(errno::EINVAL);
    }
    let Some(head) = guest.read(attr, 4) else { return errno::fail(errno::EFAULT) };
    let read = size(u32::from_le_bytes([head[0], head[1], head[2], head[3]]))
        .map(|n| guest.read(attr, n).map(|b| decode(&b)));
    let a = match read {
        Ok(Some(Ok(a))) => a,
        Ok(None) => return errno::fail(errno::EFAULT),
        Err(Bad::Big) | Ok(Some(Err(Bad::Big))) => {
            /* Linux tells the guest the size it knows. */
            guest.write(attr, &(VER1 as u32).to_le_bytes());
            return errno::fail(errno::E2BIG);
        }
        Err(bad) | Ok(Some(Err(bad))) => return fail(bad),
    };
    /* Negative is EINVAL even where KEEP_POLICY then ignores the policy. */
    if (a.policy as i32) < 0 {
        return errno::fail(errno::EINVAL);
    }
    let (kernel, now) = match nice_by_pid(guest, pid) {
        Ok(found) => found,
        Err(e) => return errno::fail(e),
    };
    match judge(&a, now) {
        Ok(Some(nice)) => keep_nice(kernel, nice),
        Ok(None) => {}
        Err(bad) => return fail(bad),
    }
    errno::ok(0)
}

pub fn sched_getattr(guest: &Guest, pid: u64, attr: u64, room: u64, flags: u64) -> u64 {
    let room = room as u32 as usize;
    if attr == 0 || (pid as i64) < 0 || !(VER0..=4096).contains(&room) || flags != 0 {
        return errno::fail(errno::EINVAL);
    }
    let nice = match nice_by_pid(guest, pid) {
        Ok((_, nice)) => nice,
        Err(e) => return errno::fail(e),
    };
    let (bytes, len) = encode(nice, room);
    match guest.write(attr, &bytes[..len]) == len as i64 {
        true => errno::ok(0),
        false => errno::fail(errno::EFAULT),
    }
}
