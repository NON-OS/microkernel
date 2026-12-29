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

mod allocator;
mod classes;
mod error;
mod failed;
mod grow;
mod growth;
mod growth_map;
mod init;
mod park;
mod regions;
mod size_class;
mod span;
mod start;
mod stats;
mod zero_on_free;

pub use grow::grow;
pub use init::{init, init_sized, HeapError};
pub use stats::{reset_peak, stats, Stats};

/// What the crate root names the calls of the heap by.
pub mod exports {
    pub use super::failed::on_refused as heap_on_refused;
    pub use super::grow::grow as heap_grow;
    pub use super::growth::set_step_max as heap_step_max;
    pub use super::init::INITIAL_HEAP_SIZE as HEAP_SIZE;
    pub use super::init::{
        init as heap_init, init_from as heap_init_from, init_sized as heap_init_sized, HeapError,
    };
    pub use super::span::{last_refusal as heap_last_refusal, Refusal as HeapRefusal};
    pub use super::stats::{
        reset_peak as heap_reset_peak, stats as heap_stats, Stats as HeapStats,
    };
}
