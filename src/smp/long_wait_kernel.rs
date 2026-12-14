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

//! The watch of a long wait in the kernel: the clock, the stack, the
//! stuck-spin report and the table of who took each lock (long_wait.rs).

use core::panic::Location;

use super::long_wait::{self, Watch};
use super::spin_holders::{note, stack_mark};
use super::spin_report::report;

/// A wait the kernel watches.
pub type LongWait = long_wait::LongWait<Kernel>;

/// The kernel at run time.
pub struct Kernel;

impl Watch for Kernel {
    fn now() -> u64 {
        crate::time::timestamp_millis()
    }

    fn mark() -> usize {
        stack_mark()
    }

    fn report(lock: usize, site: &'static Location<'static>, sp: usize, ms: u64) {
        report(lock, site, sp, ms);
    }

    fn note(lock: usize, site: &'static Location<'static>, sp: usize) {
        note(lock, site, sp, false);
    }
}
