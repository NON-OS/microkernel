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

/*
 * The frame allocator of the boot is given what the map of the firmware calls usable
 * and nothing else, and keeps out what the running kernel stands on: its
 * bitmap and image, and every live page table. The files of the kernel, mounted
 * here, run against maps and tables built in the tests.
 */

#[allow(dead_code)]
#[path = "../../../../src/kernel_core/init/memory/fallback.rs"]
pub mod fallback;
#[allow(dead_code)]
#[path = "../../../../src/kernel_core/init/memory/bring_up.rs"]
pub mod bring_up;
#[allow(dead_code)]
#[path = "../../../../src/kernel_core/init/memory/boot_ranges.rs"]
pub mod boot_ranges;
#[allow(dead_code)]
#[path = "../../../../src/kernel_core/init/memory/table_walk.rs"]
pub mod table_walk;
#[allow(dead_code)]
#[path = "../../../../src/memory/phys/allocator/own_frames_of.rs"]
pub mod own_frames_of;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod order_tests;
