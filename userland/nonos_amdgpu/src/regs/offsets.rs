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

//! The registers that answer before IP discovery has run, at fixed dword
//! offsets in the MMIO BAR on every RDNA2 and RDNA3 part. Linux amdgpu
//! defines all five at the top of drivers/gpu/drm/amd/amdgpu/
//! amdgpu_discovery.c, which reads them to find the discovery binary.

/// A register by its dword offset in the MMIO BAR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reg(pub u32);

impl Reg {
    /// The byte of the register offset in the BAR.
    pub const fn byte(self) -> u64 {
        self.0 as u64 * 4
    }
}

/// The address of the indirect window register (mmMM_INDEX).
pub const MM_INDEX: Reg = Reg(0x0);

/// The data register of the indirect window (mmMM_DATA).
pub const MM_DATA: Reg = Reg(0x1);

/// Address bits 31 and up for the indirect window (mmMM_INDEX_HI).
pub const MM_INDEX_HI: Reg = Reg(0x6);

/// VRAM size in MiB (mmRCC_CONFIG_MEMSIZE).
pub const RCC_CONFIG_MEMSIZE: Reg = Reg(0xde3);

/// The PSP mailbox the IFWI sets when its init is done
/// (mmMP0_SMN_C2PMSG_33).
pub const MP0_SMN_C2PMSG_33: Reg = Reg(0x16061);

/// Written into MM_INDEX with the low address bits, selects VRAM rather
/// than register space through the window (amdgpu_device_mm_access writes
/// `pos | 0x80000000`).
pub const MM_INDEX_VRAM: u32 = 0x8000_0000;

/// Bit 31 of MP0_SMN_C2PMSG_33: IFWI init has finished and the discovery
/// binary is in VRAM (amdgpu_discovery_read_binary_from_mem polls it).
pub const C2PMSG_33_IFWI_INIT_DONE: u32 = 0x8000_0000;
