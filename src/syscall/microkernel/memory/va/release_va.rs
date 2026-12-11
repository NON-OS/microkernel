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

//! `release_va` returns a range to the mmap allocator of the current process, and
//! `cuts_guarded` tells whether a munmap would take only part of a guarded
//! range or its guards.

use crate::process::{current_pid, with_process_mut};

pub(crate) fn release_va(base: u64, pages: u64) -> bool {
    let Some(pid) = current_pid() else {
        return false;
    };
    with_process_mut(pid, |pcb| pcb.mmap_va.lock().release(base, pages)).unwrap_or(false)
}

/// True when a munmap of `[base, base + pages * 4 KiB)` would take part of
/// a guarded range, or its guards, but not the whole range (MmapVa::
/// cuts_guarded). Asked before anything is unmapped.
pub(crate) fn cuts_guarded(base: u64, pages: u64) -> bool {
    let Some(pid) = current_pid() else {
        return false;
    };
    with_process_mut(pid, |pcb| pcb.mmap_va.lock().cuts_guarded(base, pages)).unwrap_or(false)
}
