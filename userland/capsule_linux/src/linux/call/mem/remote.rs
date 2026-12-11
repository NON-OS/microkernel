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
//! `process_madvise`: madvise over an iovec array, for the process a pidfd
//! names. Only the caller itself can be advised (remote_rule.rs); each span
//! then goes through madvise, and the answer is the bytes advised before
//! the first span that failed, or that failure when none was.

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

use super::super::iovec::iovecs;
use super::super::spawn::pidfd::child;
use super::advise::madvise;
use super::remote_rule::{bar, Bar};

pub fn process_madvise(guest: &mut Guest, a: [u64; 6]) -> u64 {
    let (pidfd, vec, vlen, advice, flags) = (a[0], a[1], a[2], a[3], a[4]);
    if flags as u32 != 0 {
        return errno::fail(errno::EINVAL);
    }
    let spans = match iovecs(&*guest, vec, vlen) {
        Ok(spans) => spans,
        Err(e) => return errno::fail(e),
    };
    let Some((target, _)) = child(guest, pidfd) else {
        return errno::fail(errno::EBADF);
    };
    match bar(advice, target, guest.pid) {
        Some(Bar::Gone) => return errno::fail(errno::ESRCH),
        Some(Bar::Invalid) => return errno::fail(errno::EINVAL),
        Some(Bar::Privilege) => return errno::fail(errno::EPERM),
        None => {}
    }
    let mut done = 0u64;
    for (base, len) in spans {
        let r = madvise(guest, base, len, advice);
        if (r as i64) < 0 {
            return if done > 0 { errno::ok(done) } else { r };
        }
        done += len;
    }
    errno::ok(done)
}
