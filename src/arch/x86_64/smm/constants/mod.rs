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

//! SMM constants: SMRAM layout, AMD and Intel SMM MSRs, CR4 SMEP/SMAP bits,
//! SMI_EN and SMI_STS register bits, and the SMRAMC register.

mod memory;
mod msr;
mod smi;
mod smramc;

pub use memory::*;
pub use msr::{amd_msr, cr4, intel_msr};
pub use smi::{smi_en, SMI_EN_OFFSET, SMI_STS_OFFSET};
pub use smramc::{bits as smramc_bits, SMRAMC_REGISTER};
