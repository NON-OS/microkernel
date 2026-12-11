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

//! Where the SME state of a task lies in its save area, from the streaming
//! vector length (SVL, in bytes, as RDSVL reads it): the 32 Z registers of
//! SVL bytes each, the 16 P registers of SVL/8, the ZA array of SVL rows of
//! SVL bytes, then the 64 bytes of ZT0 where the core has SME2. On the M5 the
//! SVL is 64, so the area is 6,336 bytes with ZT0. Every part starts
//! 16-aligned, which the stores of the assembly need. Pure.

/// The bounds of the architecture on the SVL: a power of two, 128 to 2048 bits.
pub const SVL_MIN: usize = 16;
pub const SVL_MAX: usize = 256;
pub const ZT0_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmeLayout {
    pub svl: usize,
    pub sme2: bool,
}

impl SmeLayout {
    /// None for an SVL the architecture does not allow.
    pub const fn new(svl: usize, sme2: bool) -> Option<Self> {
        if svl < SVL_MIN || svl > SVL_MAX || !svl.is_power_of_two() {
            return None;
        }
        Some(SmeLayout { svl, sme2 })
    }

    pub const fn z(&self) -> usize {
        0
    }

    pub const fn p(&self) -> usize {
        32 * self.svl
    }

    pub const fn za(&self) -> usize {
        self.p() + 16 * (self.svl / 8)
    }

    pub const fn zt0(&self) -> usize {
        self.za() + self.svl * self.svl
    }

    /// The length of the whole area.
    pub const fn size(&self) -> usize {
        self.zt0() + if self.sme2 { ZT0_BYTES } else { 0 }
    }
}

/// The two bits of SVCR: streaming mode and ZA on.
pub const SVCR_SM: u64 = 1 << 0;
pub const SVCR_ZA: u64 = 1 << 1;

/// The parts of the area a save with this SVCR fills, and so a restore
/// loads: Z and P only in streaming mode, ZA (and ZT0 with SME2) only with
/// ZA on. Neither bit: nothing beyond the FP/SIMD context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    pub z_and_p: bool,
    pub za: bool,
    pub zt0: bool,
}

pub const fn parts(svcr: u64, layout: &SmeLayout) -> Parts {
    let za = svcr & SVCR_ZA != 0;
    Parts { z_and_p: svcr & SVCR_SM != 0, za, zt0: za && layout.sme2 }
}

/// What `save` read on the way: the SVCR, the FPSR, which leaving
/// streaming mode resets and the FP/SIMD save after it would miss, and the
/// FPCR, which the architecture keeps there but QEMU 8.2 zeroes with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub svcr: u64,
    pub fpsr: u64,
    pub fpcr: u64,
}
