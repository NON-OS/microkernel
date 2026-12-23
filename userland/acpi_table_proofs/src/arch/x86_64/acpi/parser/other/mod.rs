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

//! The table decoders, mounted as shipped. Each reads the bytes of one table
//! and no pointer; their loaders, which map the tables, are not mounted.

#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/hmat_decode.rs"]
pub mod hmat_decode;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/hmat_entry.rs"]
pub mod hmat_entry;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/hpet_decode.rs"]
pub mod hpet_decode;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/lpit_decode.rs"]
pub mod lpit_decode;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/lpit_entry.rs"]
pub mod lpit_entry;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/mcfg_decode.rs"]
pub mod mcfg_decode;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/missing.rs"]
pub mod missing;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/slit_matrix.rs"]
pub mod slit_matrix;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/srat_decode.rs"]
pub mod srat_decode;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/srat_entry.rs"]
pub mod srat_entry;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/wdat_decode.rs"]
pub mod wdat_decode;
#[path = "../../../../../../../../src/arch/x86_64/acpi/parser/other/wdat_entry.rs"]
pub mod wdat_entry;
