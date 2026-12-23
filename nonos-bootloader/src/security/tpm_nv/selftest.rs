// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use super::consts::{RC_NO_TPM, RC_NV_UNINITIALIZED};
use super::define::nv_define_counter;
use super::increment::nv_increment;
use super::read::nv_read_counter;
use crate::security::tpm_extend::tpm_present;
use uefi::table::boot::BootServices;

/*
 * Whether the TPM's NV counter answers, and its value. It used to increment
 * the counter twice on every boot to show it moved, which made it a count of
 * every boot, readable by anyone who can read the TPM: a record an amnesic
 * system must not leave. It now only reads. A counter defined and never
 * incremented cannot be read, so on that first boot alone it is incremented
 * once; after that no boot writes it. Saving kernel setup does, once a save
 * (settings.rs), so it counts what a person saved and never what was started.
 *
 * The counter is read first and defined only when the TPM has no index
 * there: the define is authorised by the owner, and once MkTpmOwner has
 * sealed the owner (NKA-2026-006) that authorisation is no longer the empty
 * password, while the index, defined on an earlier boot, still reads.
 */
pub fn tpm_counter_selftest(bs: &BootServices) -> Result<u64, u32> {
    if !tpm_present(bs) {
        return Err(RC_NO_TPM);
    }
    match nv_read_counter(bs) {
        Err(rc) if no_such_index(rc) => {
            nv_define_counter(bs)?;
            first_read(bs)
        }
        Err(rc) if rc == RC_NV_UNINITIALIZED => first_read(bs),
        other => other,
    }
}

/// TPM_RC_HANDLE in format one, at any handle position: nothing defined.
fn no_such_index(rc: u32) -> bool {
    rc & 0x80 != 0 && rc & 0x3F == 0x0B
}

/// A counter defined and never incremented: incremented once, then read.
fn first_read(bs: &BootServices) -> Result<u64, u32> {
    match nv_read_counter(bs) {
        Err(rc) if rc == RC_NV_UNINITIALIZED => {
            nv_increment(bs)?;
            nv_read_counter(bs)
        }
        other => other,
    }
}
