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

//! The module table the loader hands over, read through the directmap.
//!
//! The loader records the table by its physical address, as it does every
//! other handoff pointer. Dereferencing that address as a kernel pointer
//! faulted in ring 0 on the first `MkInstallSource` call, so the table is
//! translated here, with its last byte checked as well as its first.

use crate::boot::handoff::get_handoff;
use crate::boot::handoff::types::{
    floor_approval_shaped, Module, BOOT_MEDIA_LEN, MODULE_KIND_BOOT_MEDIA,
    MODULE_KIND_FLOOR_APPROVAL,
};
use crate::memory::addr::PhysAddr;
use crate::memory::unified::phys_to_virt;

/// The first recorded module of `kind` with a non-empty image, by value.
/* A boot media record of any other length is not the layout of the loader, and
 * is not handed to the installer to be misread. */
pub fn find(kind: u64) -> Option<Module> {
    table()?.iter().copied().find(|m| m.kind as u64 == kind && m.size > 0 && well_formed(m))
}

/// The first recorded module of `kind` whatever its size: for a record whose
/// absence and emptiness mean different things.
pub fn find_kind(kind: u64) -> Option<Module> {
    table()?.iter().copied().find(|m| m.kind as u64 == kind)
}

fn table() -> Option<&'static [Module]> {
    let handoff = get_handoff()?;
    let count = handoff.modules.count as usize;
    // The count of the loader, multiplied checked: a corrupt one is no record.
    let bytes = count.checked_mul(core::mem::size_of::<Module>())? as u64;
    if bytes == 0 {
        return None;
    }
    let first = handoff.modules.ptr;
    let last = first.checked_add(bytes - 1)?;
    phys_to_virt(PhysAddr::new(last))?;
    let virt = phys_to_virt(PhysAddr::new(first))?;
    // SAFETY: the loader wrote this array into loader
    // memory before the jump, the kernel never frees loader memory, and both
    // ends of the array were just checked to lie under the directmap.
    Some(unsafe { core::slice::from_raw_parts(virt.as_u64() as *const Module, count) })
}

fn well_formed(m: &Module) -> bool {
    match m.kind {
        MODULE_KIND_BOOT_MEDIA => m.size == BOOT_MEDIA_LEN as u64,
        MODULE_KIND_FLOOR_APPROVAL => floor_approval_shaped(m.size),
        _ => true,
    }
}
