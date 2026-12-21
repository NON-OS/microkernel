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

//! The table parsers a PC server shares with an Arm one, SPCR and PCCT,
//! mounted as shipped with the header check and field readers they use.

#[path = "../../../../../../src/arch/aarch64/acpi/le.rs"]
pub mod le;
#[path = "../../../../../../src/arch/aarch64/acpi/pcct.rs"]
pub mod pcct;
#[path = "../../../../../../src/arch/aarch64/acpi/pcct_extended.rs"]
pub mod pcct_extended;
#[path = "../../../../../../src/arch/aarch64/acpi/pcct_subspace.rs"]
pub mod pcct_subspace;
#[path = "../../../../../../src/arch/aarch64/acpi/pcct_types.rs"]
pub mod pcct_types;
#[path = "../../../../../../src/arch/aarch64/acpi/sdt.rs"]
pub mod sdt;
#[path = "../../../../../../src/arch/aarch64/acpi/spcr.rs"]
pub mod spcr;
#[path = "../../../../../../src/arch/aarch64/acpi/spcr_fields.rs"]
pub mod spcr_fields;
#[path = "../../../../../../src/arch/aarch64/acpi/spcr_tail.rs"]
pub mod spcr_tail;
