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

//! Multiboot2 layouts the proofs check: the header and tag constants, the
//! boot information records, the ACPI RSDP record, the hypervisor platform
//! enum and the counters. The kernel boots through UEFI and never parses a
//! Multiboot2 information block, so nothing in the kernel calls these.

pub mod constants;
pub mod header;
pub mod modules_acpi;
pub mod modules_types;
pub mod platform_types;
pub mod stats;
pub mod structures_header;
