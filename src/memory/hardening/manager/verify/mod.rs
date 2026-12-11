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

//! Kernel integrity verification: read-only image reads, the integrity and
//! page table checks, section permission faults, and module memory
//! protection init.

pub(super) mod helpers;
mod image_range;
mod integrity;
mod protection;
mod section_fault;
mod section_perms;

pub use helpers::read_image_bytes;
pub use integrity::{verify_kernel_data_integrity, verify_kernel_page_tables};
pub use protection::init_module_memory_protection;
pub use section_fault::{Granted, SectionFault};
pub use section_perms::first_fault as section_first_fault;
