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
//! Tide on a host: the thread pool and the model loader the bench programs
//! share.

pub mod asks;
pub mod beside;
pub mod beside_rate;
mod blocks;
mod class;
pub mod det;
pub mod direct;
mod direct_flight;
mod direct_queue;
mod direct_span;
#[cfg(test)]
mod direct_tests;
pub mod drafts;
#[cfg(test)]
mod drafts_tests;
pub mod fitted;
pub mod forced;
mod header;
mod keeping;
mod kept;
mod kept_alloc;
#[cfg(test)]
mod kept_tests;
#[cfg(not(target_os = "macos"))]
mod l2;
mod load;
#[cfg(target_os = "macos")]
mod macos;
pub mod parts;
mod parts_layout;
mod parts_read;
#[cfg(test)]
mod parts_tests;
#[cfg(target_arch = "x86_64")]
pub mod peak;
#[cfg(target_arch = "x86_64")]
pub mod peak_amx;
pub mod pieces;
pub mod prompts;
pub mod records;
mod rss;
pub mod stream;
mod streamed;
mod threads;
pub mod vault;
mod workload;

/// Freed large buffers are kept for the next pass rather than unmapped.
#[global_allocator]
static ALLOC: kept::Kept = kept::Kept::new();

pub use blocks::blocks;
pub use class::{best, class_named, table};
pub use header::header;
pub use keeping::Keeping;
pub use kept_alloc::{measuring, refusing};
pub use load::Loaded;
pub use rss::peak_rss_text;
pub use streamed::Streamed;
pub use threads::Threads;
pub use workload::{run_prompts, workload, Run};
