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

//! The PT_GNU_RELRO span of an address space: noted by the loader once it
//! made the span read only (elf/loader/core/relro.rs), read by MkMprotect,
//! which never makes it writable. It lives in the record of the space,
//! shrinks when MkMunmap takes pages of it (relro_trim.rs), and goes when
//! the space is taken (address_space/cleanup.rs), on every path that
//! retires one.

#[cfg(not(target_arch = "x86_64"))]
use crate::arch::run_without_interrupts as without_interrupts;
#[cfg(target_arch = "x86_64")]
use crate::arch::x86_64::idt::without_interrupts;
use crate::smp::lock_responsive;

use super::globals::PAGING_MANAGER;

/// Note [start, end) in `asid`. A second image in one space widens the span
/// to hold both, which refuses more and never less. False when there is no
/// such space.
pub fn note_relro_in_asid(asid: u32, start: u64, end: u64) -> bool {
    without_interrupts(|| {
        let mut m = lock_responsive(&PAGING_MANAGER);
        let Some(space) = m.address_spaces.get_mut(&asid) else { return false };
        space.relro = Some(match space.relro {
            Some((lo, hi)) => (lo.min(start), hi.max(end)),
            None => (start, end),
        });
        true
    })
}

/// The span noted for `asid`, if any.
pub fn relro_in_asid(asid: u32) -> Option<(u64, u64)> {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).address_spaces.get(&asid)?.relro)
}

/// Trim the span of `asid` by [start, end), which MkMunmap has just
/// unmapped (relro_trim.rs says what is left).
pub fn trim_relro_in_asid(asid: u32, start: u64, end: u64) {
    without_interrupts(|| {
        let mut m = lock_responsive(&PAGING_MANAGER);
        if let Some(space) = m.address_spaces.get_mut(&asid) {
            space.relro = space.relro.and_then(|span| super::relro_trim::trimmed(span, start, end));
        }
    })
}
