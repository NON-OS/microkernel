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

//! The register map the init path reads: the BARs, the registers that
//! work before IP discovery, the header of the discovery binary, and the GC
//! registers resolved through the bases discovery reports.

mod bar;
mod discovery;
mod gc;
mod offsets;

pub use bar::{layout, Bar, BarRefusal, Layout, DOORBELL_BAR, MMIO_BAR, MMIO_NEED, VRAM_BAR};
pub use discovery::{binary_header, table_offset, BinaryHeader, DiscoveryRefusal};
pub use discovery::{BINARY_SIGNATURE, IP_DISCOVERY_SIGNATURE, TMR_OFFSET};
pub use gc::{resolve, IpReg, IpRefusal, GRBM_SOFT_RESET, GRBM_STATUS, GRBM_STATUS_GUI_ACTIVE};
pub use offsets::{Reg, C2PMSG_33_IFWI_INIT_DONE, MM_INDEX_VRAM};
pub use offsets::{MM_DATA, MM_INDEX, MM_INDEX_HI, MP0_SMN_C2PMSG_33, RCC_CONFIG_MEMSIZE};
