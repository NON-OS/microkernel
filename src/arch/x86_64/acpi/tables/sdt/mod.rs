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

//! The ACPI system description table basics: `SdtHeader`, `GenericAddress`,
//! `AddressSpace`, `sdt_entry_count` with its `MAX_TABLE_BYTES` limit and
//! `table_span`.

mod address_space;
mod entry_count;
mod generic_address;
mod header;
mod span;

pub use address_space::AddressSpace;
pub use entry_count::{sdt_entry_count, MAX_TABLE_BYTES};
pub use generic_address::GenericAddress;
pub use header::SdtHeader;
pub use span::table_span;
