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

//! A wait on a lock `lock_responsive` does not take, such as the lock of an
//! address space (syscall/microkernel/memory/space_lock.rs), fed to the same
//! report: once it has lasted REPORT_MS it says so in one set of lines,
//! naming where it waits and where the lock was taken (spin_report.rs).

use core::panic::Location;

use super::spin_holders::{note, stack_mark};
use super::spin_report::report;
use super::spin_watch::due;

/// One wait, from its first try to the take.
pub struct LongWait {
    lock: usize,
    site: &'static Location<'static>,
    sp: usize,
    start: u64,
    reported: bool,
}

impl LongWait {
    /// A wait on `lock` begins at the caller.
    #[track_caller]
    pub fn begin<T>(lock: &T) -> Self {
        Self {
            lock: lock as *const T as usize,
            site: Location::caller(),
            sp: stack_mark(),
            start: crate::time::timestamp_millis(),
            reported: false,
        }
    }

    /// After a try that failed: the report, once, when it is due.
    pub fn again(&mut self) {
        let now = crate::time::timestamp_millis();
        if due(self.start, now, self.reported) {
            self.reported = true;
            report(self.lock, self.site, self.sp, now - self.start);
        }
    }

    /// The lock was taken: noted, so a later waiter can name its holder.
    pub fn taken(self) {
        note(self.lock, self.site, self.sp, false);
    }
}
