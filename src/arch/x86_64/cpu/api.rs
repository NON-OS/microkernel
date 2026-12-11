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

//! The public API of the CPU module: re-exports the vendor, ID, feature, cache,
//! topology, per-CPU and stats getters, and `init`, `init_ap`.

pub use super::api_getters::{
    cache_info, cpu_count, cpu_id, current_cpu_id, features, get_stats, has_feature, per_cpu_data,
    topology, vendor,
};
pub use super::api_init::{init, init_ap, is_initialized};
