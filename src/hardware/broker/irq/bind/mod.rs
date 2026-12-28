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

//! The x86 IRQ bind path: IOAPIC INTx routing and PCI MSI and MSI-X
//! programming with optional interrupt remapping; declares the steps and
//! re-exports `bind` and teardown helpers.

// x86-only: IO-APIC redirect (INTx) + PCI MSI-X capability program.
#![cfg(target_arch = "x86_64")]

#[cfg(feature = "nonos-iommu-amdvi")]
mod amd_remap;
#[cfg(feature = "nonos-iommu-amdvi")]
mod amd_route;
mod bind;
mod enter;
mod grant_run;
mod handle_view;
mod intx;
mod intx_line;
mod intx_mode;
mod intx_open;
mod intx_say;
mod message;
mod msi;
mod msi_layout;
mod msi_program;
mod msi_route;
mod msix;
mod msix_route;
mod msix_share;
mod quiet;
#[cfg(feature = "nonos-iommu-intremap")]
mod remap;
mod remap_rule;
mod remap_vendor;
mod sentinels;
mod teardown;

pub use bind::bind;
pub(super) use message::release as release_irte;
pub(super) use sentinels::NO_LINE;
pub(super) use teardown::{disable_msi_for_device, disable_msix_for_device, teardown_msix_vector};
