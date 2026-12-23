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

//! The handler table and the claim table, one slot per `intid::slot`, and
//! the free, kernel and capsule claim values.

use core::sync::atomic::{AtomicPtr, AtomicU8};

use super::super::intid::SLOTS;

// Indexed by `intid::slot`: the lines, the LPIs the kernel hands out, then
// the lines only an Apple AIC has.
pub(super) static IRQ_HANDLERS: [AtomicPtr<()>; SLOTS] =
    [const { AtomicPtr::new(core::ptr::null_mut()) }; SLOTS];

pub(super) const OWNER_FREE: u8 = 0;
pub(super) const OWNER_KERNEL: u8 = 1;
pub(super) const OWNER_CAPSULE: u8 = 2;

pub(super) static IRQ_OWNERS: [AtomicU8; SLOTS] = [const { AtomicU8::new(OWNER_FREE) }; SLOTS];
