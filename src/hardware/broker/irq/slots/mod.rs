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

//! Per-vector IRQ slots, written in syscall context, read in hard IRQ
//! context: the slot table, the bitmap of taken vectors, and the state a
//! grant sets on its slot.

mod bitmap;
mod state;
mod table;

pub(super) use bitmap::{free_contiguous, free_slot, try_alloc_contiguous, try_alloc_slot};
pub(super) use state::{activate, arm_waiter, deactivate, disarm_waiter, read_counters};
pub(super) use table::SLOTS;
