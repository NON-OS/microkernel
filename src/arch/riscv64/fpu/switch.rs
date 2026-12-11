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

//! Context-switch FP hooks: `save_outgoing` saves dirty state and turns the
//! unit off; `prepare_incoming` restores saved state for the next task.

use super::current::with_slot;
use super::enable::{disable, enable_initial, mark_dirty};
use super::restore::restore;
use super::save::save;

pub fn save_outgoing() {
    with_slot(|slot| {
        if slot.enabled && slot.dirty {
            // SAFETY: the slot is enabled, so the unit is on and its
            // registers are those of this thread; `slot.ctx` is borrowed exclusively.
            unsafe { save(&mut slot.ctx) };
            slot.valid = true;
            slot.dirty = false;
        }
        slot.enabled = false;
    });
    disable();
}

pub fn prepare_incoming() {
    if with_slot(|slot| {
        if slot.valid {
            enable_initial();

            // SAFETY: the unit was just turned on, so the loads do not trap;
            // `slot.ctx` is the saved state of this thread.
            unsafe { restore(&slot.ctx) };
            mark_dirty();
            slot.enabled = true;
            slot.dirty = false;
        } else {
            disable();
            slot.enabled = false;
        }
    })
    .is_none()
    {
        disable();
    }
}
