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

//! Registers past discovery are named relative to one of an IP block
//! segment bases, which the discovery table gives per part (Linux keeps
//! them in adev->reg_offset and adds them in SOC15_REG_OFFSET).

use super::offsets::Reg;

/// A register as an IP block offset header names it: a dword offset
/// from the base in segment `base_idx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IpReg {
    pub base_idx: u8,
    pub offset: u32,
}

/// The GRBM status register: mmGRBM_STATUS 0x0da4, BASE_IDX 0, in
/// asic_reg/gc/gc_10_3_0_offset.h; regGRBM_STATUS, the same, in
/// gc_11_0_0_offset.h.
pub const GRBM_STATUS: IpReg = IpReg { base_idx: 0, offset: 0x0da4 };

/// The GRBM soft reset register: mmGRBM_SOFT_RESET 0x0da8, BASE_IDX 0, in
/// the same two headers.
pub const GRBM_SOFT_RESET: IpReg = IpReg { base_idx: 0, offset: 0x0da8 };

/// GRBM_STATUS bit 31: the graphics engine is busy
/// (GRBM_STATUS__GUI_ACTIVE_MASK, gc_10_3_0_sh_mask.h).
pub const GRBM_STATUS_GUI_ACTIVE: u32 = 0x8000_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpRefusal {
    /// Discovery gave the block no base for this segment.
    NoBase { base_idx: u8 },
    /// Base plus offset does not fit 32 bits.
    Overflow { base: u32, offset: u32 },
}

/// The dword of the register offset in the MMIO BAR, given the bases of the block.
pub fn resolve(reg: IpReg, bases: &[u32]) -> Result<Reg, IpRefusal> {
    let base = *bases.get(reg.base_idx as usize).ok_or(IpRefusal::NoBase { base_idx: reg.base_idx })?;
    let at = base.checked_add(reg.offset).ok_or(IpRefusal::Overflow { base, offset: reg.offset })?;
    Ok(Reg(at))
}
