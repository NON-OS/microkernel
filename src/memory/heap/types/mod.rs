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

//! The heap allocator types: `SecureHeapAllocator`, its alloc and dealloc
//! paths, size bins, regions, `AllocationHeader`, and the statistics types.

mod alloc_impl;
mod allocator;
mod bins;
mod bootstrap;
pub(super) mod canary;
mod dealloc_impl;
mod front;
mod global_alloc;
mod header;
mod region_alloc;
mod region_extent;
mod region_pick;
mod regions;
mod statistics;
mod stats;

pub use allocator::SecureHeapAllocator;
pub use bootstrap::BootstrapHeapMemory;
pub use header::AllocationHeader;
pub use statistics::HeapStatistics;
pub use stats::HeapStats;
