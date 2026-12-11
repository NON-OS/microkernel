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

//! Auto end-of-interrupt mode: `enable_aeoi` reprograms both PICs with the
//! AEOI bit in ICW4; `disable_aeoi` restores normal ICW4 and masks all.

use super::constants::*;
use super::error::{PicError, PicResult};
use super::mask::mask_all_internal;
use super::ops_reinit::reinit_with_icw4;
use super::state::{is_disabled, is_initialized};
use crate::memory::proof::{self, CapTag};

/// # Safety
/// Interrupts off: the 8259s are reprogrammed in place.
pub unsafe fn enable_aeoi() -> PicResult<()> {
    // SAFETY: the contract of this fn; reinit_with_icw4 keeps the vector offsets
    // and masks, changing only ICW4 to auto end-of-interrupt.
    unsafe {
        if !is_initialized() {
            return Err(PicError::NotInitialized);
        }
        if is_disabled() {
            return Err(PicError::Disabled);
        }
        let icw4 = ICW4_8086 | ICW4_AEOI;
        reinit_with_icw4(0x20, 0x28, icw4, icw4);
        proof::audit_phys_alloc(0x8259_0002, 1, CapTag::KERNEL);
        Ok(())
    }
}

/// # Safety
/// Interrupts off: the 8259s are reprogrammed in place.
pub unsafe fn disable_aeoi() -> PicResult<()> {
    // SAFETY: the contract of this fn; the reinit keeps the offsets, puts back the
    // normal ICW4, then masks every line.
    unsafe {
        if !is_initialized() {
            return Err(PicError::NotInitialized);
        }
        reinit_with_icw4(0x20, 0x28, ICW4_8086, ICW4_8086);
        mask_all_internal();
        proof::audit_phys_alloc(0x8259_0003, 0, CapTag::KERNEL);
        Ok(())
    }
}
