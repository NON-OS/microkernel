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

//! `dispatch`: calls the handler registered for a PLIC interrupt source,
//! returning false for an unregistered or out-of-range one.

use core::sync::atomic::Ordering;

use super::state::{IRQ_HANDLERS, MAX_IRQ};

pub fn dispatch(irq: u32) -> bool {
    if irq == 0 || irq >= MAX_IRQ {
        return false;
    }
    let raw = IRQ_HANDLERS[irq as usize].load(Ordering::Acquire);
    if raw.is_null() {
        return false;
    }
    // SAFETY: the slots are those of the module; register stores a `fn(u32)` cast
    // to a pointer and unregister stores null, so a non-null slot turns back
    // into that fn pointer.
    let handler: fn(u32) = unsafe { core::mem::transmute(raw) };
    handler(irq);
    true
}
