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

//! Double for system/cpu/usage.rs, which reads the kernel table of
//! ticks, faults, switches and resident pages (MkProcStat): a table a test
//! or fuzz target sets, any numbers in it, summed over the threads asked
//! about as usage.rs sums them. The kernel counts never come near
//! u64::MAX, so the sum saturates here where any number may be set.

use alloc::vec::Vec;
use std::cell::RefCell;

/// usage.rs `Usage`, its fields alone.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Usage {
    pub user: u64,
    pub system: u64,
    pub faults: u64,
    pub switches: u64,
    pub resident_kb: u64,
}

thread_local! {
    static TABLE: RefCell<Vec<(u32, Usage)>> = const { RefCell::new(Vec::new()) };
}

/// The rows of the kernel from now on: each thread kernel pid and its use.
pub fn set_usage(rows: Vec<(u32, Usage)>) {
    TABLE.with(|t| *t.borrow_mut() = rows);
}

/// The use of the threads in `pids`, summed.
pub fn usage(pids: &[u32]) -> Usage {
    let mut sum = Usage::default();
    TABLE.with(|t| {
        for (_, u) in t.borrow().iter().filter(|(p, _)| pids.contains(p)) {
            sum.user = sum.user.saturating_add(u.user);
            sum.system = sum.system.saturating_add(u.system);
            sum.faults = sum.faults.saturating_add(u.faults);
            sum.switches = sum.switches.saturating_add(u.switches);
            sum.resident_kb = sum.resident_kb.saturating_add(u.resident_kb);
        }
    });
    sum
}
