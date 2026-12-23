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

//! The rollback record of this boot, read from the module table by the
//! rule in types/rollback_rule.rs: none when the loader sent none.

use super::super::types::rollback::{MODULE_KIND_ROLLBACK, ROLLBACK_LEN};
use super::super::types::rollback_rule::{read, RollbackFacts, RollbackRefusal};
use crate::memory::addr::PhysAddr;
use crate::memory::unified::phys_to_virt;
use crate::syscall::microkernel::install_source_modules::find;

pub fn rollback_facts() -> Option<Result<RollbackFacts, RollbackRefusal>> {
    let m = find(u64::from(MODULE_KIND_ROLLBACK))?;
    if m.size != ROLLBACK_LEN as u64 {
        return Some(Err(RollbackRefusal::Length));
    }
    phys_to_virt(PhysAddr::new(m.base.checked_add(m.size - 1)?))?;
    let virt = phys_to_virt(PhysAddr::new(m.base))?;
    // SAFETY: the loader wrote this record into loader
    // memory before the jump, the kernel never frees loader memory, both ends
    // were just checked to lie under the directmap, and bytes have no
    // alignment.
    let bytes = unsafe { core::slice::from_raw_parts(virt.as_u64() as *const u8, ROLLBACK_LEN) };
    Some(read(bytes))
}
