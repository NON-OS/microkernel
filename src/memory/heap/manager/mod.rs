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

//! The kernel heap manager: bootstrap and full init, sizing, the global
//! allocator statics, statistics and the integrity walk.

mod api;
mod bootstrap;
mod globals;
mod init;
pub(crate) mod sizing;
mod verify;

pub use api::get_allocator;
pub use api::{get_heap_stats, heap_total_size};
pub use bootstrap::{init_bootstrap, is_using_bootstrap};
pub use globals::{get_timestamp, HEAP_STATS};
pub use init::init;
pub use verify::verify_heap_integrity;
