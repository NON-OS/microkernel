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

//! The UEFI firmware tables: the table header, memory descriptors and
//! types, the runtime services table and the EFI time records.

mod header;
mod memory;
mod memory_desc;
mod memory_type;
mod runtime;
mod time;

pub use header::TableHeader;
pub use memory::{MemoryDescriptor, MemoryType};
pub use runtime::RuntimeServices;
pub use time::{EfiTime, EfiTimeCapabilities};
