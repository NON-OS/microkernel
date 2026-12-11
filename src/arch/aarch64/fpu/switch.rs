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

//! FP state on a task switch: the registers of the outgoing task are saved when
//! dirty, and the incoming task are loaded when it has a valid save.

use super::current::with_slot;
use super::enable::{disable, enable};
use super::restore::restore;
use super::save::save;
use super::slot::FpSimdSlot;

pub fn save_outgoing() {
    with_slot(out_slot);
    disable();
}

pub fn prepare_incoming() {
    if with_slot(in_slot).is_none() {
        disable();
    }
}

/// The outgoing task half of a switch, on its slot.
pub(super) fn out_slot(slot: &mut FpSimdSlot) {
    super::sme_tpidr2::keep(slot);
    // Before the FP/SIMD save: it leaves streaming mode, where that save
    // would be illegal, and shuts SME.
    super::sme_switch::out(slot);
    if slot.enabled && slot.dirty {
        // SAFETY: the slot is enabled, so the unit is on and its
        // registers are those of this thread; `slot.ctx` is borrowed exclusively.
        unsafe { save(&mut slot.ctx) };
        slot.valid = true;
        slot.dirty = false;
    }
    slot.enabled = false;
}

/// The incoming task half of a switch, on its slot.
pub(super) fn in_slot(slot: &mut FpSimdSlot) {
    super::sme_tpidr2::put(slot);
    if slot.valid {
        enable();

        // SAFETY: the unit was just turned on, so the loads do not trap;
        // `slot.ctx` is the saved state of this thread.
        unsafe { restore(&slot.ctx) };
        slot.enabled = true;
        // After it: the Z registers overlay the Q registers just loaded.
        super::sme_switch::back_in(slot);
        // Live at EL0 with no trap left to say when it writes them, so the
        // registers count as changed until `save_outgoing` keeps them.
        slot.dirty = true;
    } else {
        disable();
        slot.enabled = false;
    }
}
