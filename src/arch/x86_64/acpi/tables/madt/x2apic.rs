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

//! Re-exports the MADT x2APIC entries: `MadtLocalX2Apic`,
//! `MadtLocalX2ApicNmi` and `MadtMultiprocessorWakeup`.

pub use super::x2apic_local::MadtLocalX2Apic;
pub use super::x2apic_nmi::MadtLocalX2ApicNmi;
pub use super::x2apic_wakeup::MadtMultiprocessorWakeup;
