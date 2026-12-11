// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/` this crate reaches, each included by #[path].

pub mod aml;

#[path = "../../../../../../../../src/arch/x86_64/acpi/data/mod.rs"]
pub mod data;

pub mod hw;

pub mod parser;

pub mod tables;

pub use data::{AcpiData, AcpiStats, InterruptOverride, IoApicInfo, NmiConfig, NumaMemoryRegion, PcieSegment, ProcessorInfo};
pub use tables::{madt_flags, Madt, MadtEntryHeader, MadtEntryType, MadtInterruptOverride, MadtIoApic, MadtLocalApic, MadtLocalApicNmi, MadtLocalApicOverride, MadtLocalX2Apic, MadtLocalX2ApicNmi, MadtNmiSource, PmProfile, SdtHeader};
