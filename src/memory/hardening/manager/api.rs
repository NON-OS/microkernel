// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The hardening API: `check_guard_page_access` counts hits on a known
//! guard page, and `track_allocation` and `track_deallocation` feed the
//! allocation tracker; `init` is re-exported.

use super::core::{HARDENING_STATS, MEMORY_HARDENING};
pub use super::init::init;
use crate::memory::addr::VirtAddr;

pub fn check_guard_page_access(addr: VirtAddr) -> bool {
    if MEMORY_HARDENING.check_guard_page_violation(addr) {
        HARDENING_STATS.increment_guard_violations();
        true
    } else {
        false
    }
}

pub fn track_allocation(addr: u64, size: usize) -> u64 {
    MEMORY_HARDENING.track_allocation(addr, size)
}
pub fn track_deallocation(addr: u64) -> Result<(), &'static str> {
    MEMORY_HARDENING.track_deallocation(addr)
}
