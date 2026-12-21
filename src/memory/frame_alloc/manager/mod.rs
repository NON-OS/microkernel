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

//! The frame allocator front: global instance and init, frame allocate,
//! zeroed allocate and free, region add, stats and frame zeroing.

mod alloc;
mod global;
mod promise;
mod stats;
mod zero;

pub use alloc::{add_memory_region, allocate_frame, allocate_zeroed_frame, deallocate_frame};
pub use global::{get_allocator, init, is_initialized};
pub use promise::FramePromise;
pub use stats::{get_stats, total_free_frames};
pub use zero::zero_frame;
