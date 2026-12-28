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
//! The memory of this machine as the firmware map counts it: all of it,
//! and what is still free for the kernel, which takes conventional memory
//! alone (src/boot/handoff/types/memory_read.rs).

extern crate alloc;

use alloc::vec;
use uefi::prelude::*;
use uefi::table::boot::MemoryType;

const MIB: u64 = 1 << 20;
const PAGE: u64 = 4096;

/// (memory, free), in MiB; None when the map could not be read.
pub fn room(bs: &BootServices) -> Option<(u64, u64)> {
    let size = bs.memory_map_size();
    let mut buf = vec![0u8; size.map_size + size.entry_size * 8];
    let map = bs.memory_map(&mut buf).ok()?;
    let not_ram = [
        MemoryType::RESERVED,
        MemoryType::UNUSABLE,
        MemoryType::ACPI_NON_VOLATILE,
        MemoryType::MMIO,
        MemoryType::MMIO_PORT_SPACE,
        MemoryType::PAL_CODE,
    ];
    let (mut ram, mut free) = (0u64, 0u64);
    for d in map.entries() {
        let bytes = d.page_count.saturating_mul(PAGE);
        if !not_ram.contains(&d.ty) {
            ram = ram.saturating_add(bytes);
        }
        if d.ty == MemoryType::CONVENTIONAL {
            free = free.saturating_add(bytes);
        }
    }
    Some((ram / MIB, free / MIB))
}
