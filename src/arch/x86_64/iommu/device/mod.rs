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

//! VT-d device operations: PCI BDF to source id, mapping and unmapping a
//! device into a domain, and blocking a device.

mod attach_steps;
mod bdf_to_source_id;
mod block_device;
mod map_device;
pub mod release_time;
mod unmap_device;

pub use bdf_to_source_id::bdf_to_source_id;
pub use block_device::block_device;
pub use map_device::map_device;
pub use unmap_device::unmap_device;
