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

/*
 * Interrupt remapping: the table address register, the remapped-format
 * entry, the remappable MSI message and the entry allocator, included by
 * path and checked against VT-d 3.4 chapter 5 and section 9.10.
 */

#[path = "../../../../src/hardware/broker/irq/bind/amd_route.rs"]
pub mod amd_route;
mod amd_route_tests;
#[path = "../../../../src/arch/x86_64/iommu/remap/ioapic_rte.rs"]
pub mod ioapic_rte;
mod ioapic_rte_tests;
#[path = "../../../../src/arch/x86_64/iommu/remap/irte.rs"]
pub mod irte;
mod message_tests;
#[path = "../../../../src/arch/x86_64/iommu/remap/msi.rs"]
pub mod msi;
#[path = "../../../../src/arch/x86_64/iommu/regs/offsets/remap.rs"]
pub mod regs;
#[path = "../../../../src/hardware/broker/irq/bind/remap_rule.rs"]
pub mod remap_rule;
mod rte_tests;
mod slot_tests;
#[path = "../../../../src/arch/x86_64/iommu/remap/slots.rs"]
pub mod slots;
mod strict_tests;
mod tests;
