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

//! Initialize the layout, physical and frame allocators, heap, memory safety and KASLR.

use super::super::{buddy_alloc as allocator, heap, kaslr, layout, phys, safety};
use crate::memory::addr::PhysAddr;

/// Initialize memory subsystems in order and return the first initialization error.
pub fn init_all_memory_subsystems() -> Result<(), &'static str> {
    layout::validate_layout().map_err(|_| "Layout validation failed")?;
    phys::init(PhysAddr::new(0x100000), PhysAddr::new(0x40000000))
        .map_err(|_| "Physical memory init failed")?;
    super::super::frame_alloc::init().map_err(|_| "Frame allocator init failed")?;
    heap::init().map_err(|_| "Heap init failed")?;
    allocator::init().map_err(|_| "Allocator init failed")?;
    safety::init().map_err(|_| "Safety module init failed")?;
    super::super::hardening::init_module_memory_protection();
    kaslr::validate().map_err(|_| "KASLR validation failed")?;
    Ok(())
}
