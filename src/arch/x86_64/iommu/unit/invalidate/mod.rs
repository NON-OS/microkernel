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

//! VT-d cache invalidation: context, IOTLB and write buffer flushes for one
//! unit, and the variants applied to every unit.

mod all;
mod context;
mod every;
mod iotlb;
mod write_buffer;

pub use all::{invalidate_all, invalidate_iotlb, invalidate_iotlb_domain};
pub use context::invalidate_context_global;
pub use every::{
    flush_write_buffers_all_units, invalidate_all_units, invalidate_iotlb_all_units,
    invalidate_iotlb_domain_all_units,
};
pub use iotlb::invalidate_iotlb_global;
