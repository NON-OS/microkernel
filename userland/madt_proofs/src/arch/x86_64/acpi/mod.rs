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

//! The kernel ACPI tree the MADT parser reaches: its data, the AML and
//! hardware decoders that data names, the parser and the table layouts.

pub mod aml;

#[path = "../../../../../../src/arch/x86_64/acpi/data/mod.rs"]
pub mod data;

pub mod hw;

pub mod parser;

pub mod tables;

pub use data::{
    AcpiData, AcpiStats, InterruptOverride, IoApicInfo, NmiConfig, NumaMemoryRegion, PcieSegment,
    ProcessorInfo,
};
pub use tables::{
    madt_flags, Madt, MadtEntryHeader, MadtEntryType, MadtInterruptOverride, MadtIoApic,
    MadtLocalApic, MadtLocalApicNmi, MadtLocalApicOverride, MadtLocalX2Apic, MadtLocalX2ApicNmi,
    MadtNmiSource, PmProfile, SdtHeader,
};
