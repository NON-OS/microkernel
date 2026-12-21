// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

mod alloc;
mod api;
mod contiguous;
mod free_run;
mod heap_init;
mod hold;
mod init;
mod keeping;
mod keeping_claim;
mod own_frames;
mod own_frames_of;
mod promise_rule;
mod promised;
mod query;
mod random;
mod reported;
mod reserve;
mod stretched;
mod zeroing;

pub use alloc::{allocate_frame, deallocate_frame, deallocate_frame_zeroed};
pub use api::*;
pub use contiguous::{allocate_contiguous, free_contiguous};
pub use free_run::FreeReport;
pub use heap_init::{phys_init, phys_init_keeping};
pub use init::init_with_bitmap;
pub use query::{get_zone_stats, largest_free_run, managed_range, total_memory};
pub use random::{derive_seed, mix64};
pub use reserve::{phys_keep_usable, phys_reserve, reserve_range};
pub(crate) use stretched::PhysPromise;
pub use stretched::{phys_alloc_contiguous_keeping, phys_free_contiguous_reported};
