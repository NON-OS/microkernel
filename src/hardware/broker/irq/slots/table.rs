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

//! The slot of each broker vector, all atomics, so the dispatcher reads
//! it in hard IRQ context without a lock.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64};

use crate::arch::interrupt::broker::BROKER_VEC_COUNT;

pub(in crate::hardware::broker::irq) struct IrqSlot {
    pub active: AtomicBool,
    pub seq: AtomicU64,
    pub overflow: AtomicU64,
    pub grant_id: AtomicU64,
    pub gsi: AtomicU32,
    pub waiter: AtomicU32,
}

impl IrqSlot {
    const fn new() -> Self {
        Self {
            active: AtomicBool::new(false),
            seq: AtomicU64::new(0),
            overflow: AtomicU64::new(0),
            grant_id: AtomicU64::new(0),
            gsi: AtomicU32::new(0),
            waiter: AtomicU32::new(0),
        }
    }
}

pub(in crate::hardware::broker::irq) static SLOTS: [IrqSlot; BROKER_VEC_COUNT] =
    [const { IrqSlot::new() }; BROKER_VEC_COUNT];
