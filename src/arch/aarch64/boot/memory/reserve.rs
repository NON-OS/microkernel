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

//! Taking from the frame allocator what is not free: frames no loader free
//! run covers, the device tree reserved ranges and a DMA pool carved from
//! the span of the allocator.

use super::dma_window::LowPool;
use super::ram::Ram;
use super::PAGE_SIZE;
use crate::arch::aarch64::boot::info::BootInfo;

/// Take out of the allocator hands what is not free: with the map of a loader,
/// every frame no free run covers (its own data, the runtime services);
/// what the device tree reserved; and a pool carved from the span, which is
/// the pool alone. Runs once the allocator exists and before anything has
/// asked it for a frame; ranges outside the managed span are ignored there,
/// being no to hand out.
pub(super) fn apply(info: &BootInfo, ram: &Ram, pool: Option<&LowPool>) {
    if ram.from_loader {
        crate::memory::phys::keep_usable(ram.usable.runs());
    }
    for &(start, end) in info.reserved.ranges() {
        crate::memory::phys::reserve(start, end);
    }
    if let Some(p) = pool.filter(|p| p.carved) {
        crate::memory::phys::reserve(p.base, p.base + p.pages as u64 * PAGE_SIZE);
    }
}
