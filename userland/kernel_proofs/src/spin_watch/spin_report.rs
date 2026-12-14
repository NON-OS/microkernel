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

//! The host stand-in for the stuck-spin report (smp/spin_report.rs), which
//! writes to the serial line: it keeps each report, so a test can see that
//! the kernel watch of a long wait (smp/long_wait_kernel.rs) reached it.

use std::cell::RefCell;
use std::panic::Location;

/// One report: the lock, the line of the site, the frame and the time waited.
pub(super) type Report = (usize, u32, usize, u64);

thread_local! {
    static REPORTS: RefCell<Vec<Report>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn report(lock: usize, site: &'static Location<'static>, sp: usize, ms: u64) {
    REPORTS.with(|r| r.borrow_mut().push((lock, site.line(), sp, ms)));
}

/// The reports made on this thread since the last call.
pub(super) fn reports() -> Vec<Report> {
    REPORTS.with(|r| r.take())
}
