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
//! Pure over Watch, so kernel_proofs runs this file as the kernel does
//! (spin_watch/long_wait_tests.rs); the kernel watch is long_wait_kernel.rs.

use core::marker::PhantomData;
use core::panic::Location;

use super::spin_watch::due;

/// What a wait reads and says.
pub trait Watch {
    /// The time now, in milliseconds.
    fn now() -> u64;
    /// A mark of the stack of the caller.
    fn mark() -> usize;
    /// The wait on `lock` at `site` has lasted `ms`.
    fn report(lock: usize, site: &'static Location<'static>, sp: usize, ms: u64);
    /// `lock` was taken at `site`.
    fn note(lock: usize, site: &'static Location<'static>, sp: usize);
}

/// One wait, from its first try to the take.
pub struct LongWait<W: Watch> {
    lock: usize,
    site: &'static Location<'static>,
    sp: usize,
    start: u64,
    reported: bool,
    watch: PhantomData<W>,
}

impl<W: Watch> LongWait<W> {
    /// A wait on `lock` begins at the caller.
    #[track_caller]
    pub fn begin<T>(lock: &T) -> Self {
        Self {
            lock: lock as *const T as usize,
            site: Location::caller(),
            sp: W::mark(),
            start: W::now(),
            reported: false,
            watch: PhantomData,
        }
    }

    /// After a try that failed: the report, once, when it is due.
    pub fn again(&mut self) {
        let now = W::now();
        if due(self.start, now, self.reported) {
            self.reported = true;
            W::report(self.lock, self.site, self.sp, now - self.start);
        }
    }

    /// The lock was taken: noted, so a later waiter can name its holder.
    pub fn taken(self) {
        W::note(self.lock, self.site, self.sp);
    }
}
