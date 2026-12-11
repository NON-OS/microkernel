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

//! The floor shadow recorded after the data volume of the machine opened
//! (NKA-2026-006): the rollback index the loader accepted on this boot,
//! kept in the key header when it is higher than the shadow there. The
//! loader holds its floor at the larger of the TPM floor and this shadow,
//! so a TPM clear or a deleted floor pair no longer lets an older kernel
//! boot; the current one boots and the loader raises the TPM back to it.
//! The write is a disk write, made only on a boot that keeps
//! (key_header_io.rs); a refused or failed write is said and changes
//! nothing else.

use super::key_header_io::{read_key_sector, write_key_sector};
use super::shadow_field::raised;
use crate::boot::handoff::types::{RollbackRecord, MODULE_KIND_ROLLBACK, ROLLBACK_LEN};
use crate::memory::addr::PhysAddr;
use crate::memory::unified::phys_to_virt;
use crate::syscall::microkernel::install_source_modules::find;

/// The rollback index the loader accepted, from its module record.
fn accepted() -> Option<u64> {
    let m = find(u64::from(MODULE_KIND_ROLLBACK))?;
    if m.size != ROLLBACK_LEN as u64 {
        return None;
    }
    phys_to_virt(PhysAddr::new(m.base.checked_add(m.size - 1)?))?;
    let virt = phys_to_virt(PhysAddr::new(m.base))?;
    // SAFETY: eKisNonos <ekisanon@proton.me> - the loader wrote this record into loader
    // memory before the jump, the kernel never frees loader memory, both ends
    // were just checked to lie under the directmap, and the read is unaligned.
    let r = unsafe { core::ptr::read_unaligned(virt.as_u64() as *const RollbackRecord) };
    Some(r.index)
}

/// Raise the shadow to the accepted index of this boot, if it is higher.
pub(super) fn record() {
    let Some(index) = accepted() else {
        return;
    };
    let Ok(sector) = read_key_sector() else {
        return;
    };
    let Some(sector) = raised(&sector, index) else {
        return;
    };
    match write_key_sector(&sector) {
        Ok(()) => crate::log::info!("[DATA] floor shadow raised to rollback index {}", index),
        Err(e) => crate::log::warn!("[DATA] floor shadow not written: {:?}", e),
    }
}
