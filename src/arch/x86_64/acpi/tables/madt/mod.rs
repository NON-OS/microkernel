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

//! The ACPI MADT module: the table header, entry header and every decoded
//! entry layout (local APIC, I/O APIC, overrides, NMI, x2APIC, wakeup),
//! re-exported with the `polarity` and `trigger` flag encodings.

mod entry_type_enum;
mod entry_type_flags;
mod entry_types;
mod header;
mod interrupt;
mod io_apic;
mod local_apic;
mod local_apic_entry;
mod local_apic_nmi;
mod local_apic_override;
mod x2apic;
mod x2apic_local;
mod x2apic_nmi;
mod x2apic_wakeup;

pub use entry_types::{polarity, trigger, MadtEntryType};
pub use header::{madt_flags, Madt, MadtEntryHeader};
pub use interrupt::{MadtInterruptOverride, MadtNmiSource};
pub use io_apic::{MadtIoApic, MadtIoSapic};
pub use local_apic::{MadtLocalApic, MadtLocalApicNmi, MadtLocalApicOverride};
pub use x2apic::{MadtLocalX2Apic, MadtLocalX2ApicNmi, MadtMultiprocessorWakeup};
