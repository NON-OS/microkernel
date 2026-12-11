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

//! `BootError::as_str` gives each boot failure a readable message.

use super::error_types::BootError;

impl BootError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "no error",
            Self::SerialInitFailed => "serial port initialization failed",
            Self::VgaInitFailed => "VGA display initialization failed",
            Self::CpuInitFailed => "CPU detection/initialization failed",
            Self::NoCpuid => "CPUID instruction not available",
            Self::NoLongMode => "long mode (x86_64) not supported",
            Self::NoSse => "SSE not supported (required for x86_64)",
            Self::NoSse2 => "SSE2 not supported (required for x86_64)",
            Self::NoFxsr => "FXSAVE/FXRSTOR not supported",
            Self::NoApic => "APIC not available",
            Self::NoMsr => "MSR instructions not supported",
            Self::NoPae => "PAE not supported",
            Self::GdtInitFailed => "GDT initialization failed",
            Self::GdtLoadFailed => "failed to load GDT",
            Self::TssLoadFailed => "failed to load TSS",
            Self::IdtInitFailed => "IDT initialization failed",
            Self::IdtLoadFailed => "failed to load IDT",
            Self::SseEnableFailed => "SSE/AVX enablement failed",
            Self::InvalidPageTable => "invalid page table (CR3 = 0)",
            Self::PagingNotEnabled => "paging not enabled in CR0",
            Self::PaeNotEnabled => "PAE not enabled in CR4",
            Self::LongModeNotActive => "long mode not active in EFER",
            Self::NoHigherHalf => "higher-half kernel mapping not present",
            Self::MemoryValidationFailed => "memory validation failed",
            Self::StackSetupFailed => "interrupt stack setup failed",
            Self::Timeout => "boot sequence timeout",
            Self::NoSmap => "SMAP not supported",
            Self::NoSmep => "SMEP not supported",
            Self::NoNx => "NX bit not supported",
            Self::ApicInitFailed => "APIC initialization failed",
            Self::TimerInitFailed => "timer initialization failed",
            Self::AcpiInitFailed => "ACPI initialization failed",
            Self::Unknown => "unknown boot error",
        }
    }
}
