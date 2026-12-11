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

//! What pidfd_open answers, as Linux 6.1 (the release uname names) decides
//! it: the flags first, then the number, then whether it names a process.
//! Pure, so the host proofs hold every refusal and its order.

use super::life::Life;
use crate::linux::abi::errno;

/// PIDFD_NONBLOCK, which is O_NONBLOCK. PIDFD_THREAD came with 6.9 and is
/// an unknown flag here, as it is to the release this personality claims.
pub const PIDFD_NONBLOCK: u32 = 0o4000;

/// What the family holds under the number pidfd_open was given.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Found {
    /// A process: the leader of its thread group, running or ended.
    Leader(Life),
    /// A thread that leads no group.
    Thread,
    /// Nothing the family holds.
    Nowhere,
}

/// Whether the pid argument is worth translating: a positive number with
/// flags Linux takes, so a refusal the flags earn is never read as ESRCH.
pub fn names_a_pid(pid: i32, flags: u32) -> bool {
    pid > 0 && flags & !PIDFD_NONBLOCK == 0
}

/// pidfd_open(pid, flags) verdict: the new descriptor O_NONBLOCK and
/// whether its process has already ended, or the errno. A reaped process
/// is ESRCH; a zombie still has its task, so Linux opens it.
pub fn admit(pid: i32, flags: u32, found: Found) -> Result<(bool, bool), i64> {
    if !names_a_pid(pid, flags) {
        return Err(errno::EINVAL);
    }
    match found {
        Found::Nowhere | Found::Leader(Life::Gone) => Err(errno::ESRCH),
        Found::Thread => Err(errno::EINVAL),
        Found::Leader(life) => Ok((flags & PIDFD_NONBLOCK != 0, life == Life::Ended)),
    }
}
