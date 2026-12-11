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

//! The table hwcap.rs reads: each HWCAP or HWCAP2 bit Linux sets from one
//! ID register field at or above one value (the HWCAP_CAP of the cpufeature.c rows,
//! fields as arch/arm64/tools/sysreg places them).

use super::hwcap::IdRegs;

#[derive(Clone, Copy)]
pub(super) enum Reg {
    Pfr0,
    Pfr1,
    Isar0,
    Isar1,
    Isar2,
    Mmfr0,
    Mmfr2,
}

impl IdRegs {
    pub(super) fn get(&self, r: Reg) -> u64 {
        match r {
            Reg::Pfr0 => self.pfr0,
            Reg::Pfr1 => self.pfr1,
            Reg::Isar0 => self.isar0,
            Reg::Isar1 => self.isar1,
            Reg::Isar2 => self.isar2,
            Reg::Mmfr0 => self.mmfr0,
            Reg::Mmfr2 => self.mmfr2,
        }
    }
}

/// (register, the low bit of the field, least value, the bit it sets).
pub(super) type Rule = (Reg, u32, u64, u32);

use Reg::*;

pub(super) const HWCAP: [Rule; 23] = [
    (Isar0, 4, 1, 3),   // AES
    (Isar0, 4, 2, 4),   // PMULL
    (Isar0, 8, 1, 5),   // SHA1
    (Isar0, 12, 1, 6),  // SHA2 (SHA256)
    (Isar0, 16, 1, 7),  // CRC32
    (Isar0, 20, 2, 8),  // ATOMICS (LSE)
    (Isar0, 28, 1, 12), // ASIMDRDM
    (Isar1, 12, 1, 13), // JSCVT
    (Isar1, 16, 1, 14), // FCMA
    (Isar1, 20, 1, 15), // LRCPC
    (Isar1, 0, 1, 16),  // DCPOP
    (Isar0, 32, 1, 17), // SHA3
    (Isar0, 36, 1, 18), // SM3
    (Isar0, 40, 1, 19), // SM4
    (Isar0, 44, 1, 20), // ASIMDDP
    (Isar0, 12, 2, 21), // SHA512
    (Isar0, 48, 1, 23), // ASIMDFHM
    (Pfr0, 48, 1, 24),  // DIT
    (Mmfr2, 32, 1, 25), // USCAT
    (Isar1, 20, 2, 26), // ILRCPC
    (Isar0, 52, 1, 27), // FLAGM
    (Pfr1, 4, 2, 28),   // SSBS (SSBS2)
    (Isar1, 36, 1, 29), // SB
];

pub(super) const HWCAP2: [Rule; 10] = [
    (Isar1, 0, 2, 0),   // DCPODP
    (Isar0, 52, 2, 7),  // FLAGM2
    (Isar1, 32, 1, 8),  // FRINT
    (Isar1, 52, 1, 13), // I8MM
    (Isar1, 44, 1, 14), // BF16
    (Isar1, 48, 1, 15), // DGH
    (Isar0, 60, 1, 16), // RNG
    (Mmfr0, 60, 1, 19), // ECV
    (Isar2, 0, 2, 31),  // WFXT
    (Isar1, 44, 2, 32), // EBF16
];

/// ID_AA64SMFR0_EL1 SME sub-features, as Linux names them in AT_HWCAP2:
/// (the low bit of the field, its width, least value, the bit it sets). Several are
/// one bit wide, so each is read at its own width.
pub(super) const SME_SUB: [(u32, u32, u64, u32); 11] = [
    (63, 1, 1, 30),   // SME_FA64
    (52, 4, 0xf, 24), // SME_I16I64
    (48, 1, 1, 25),   // SME_F64F64
    (44, 4, 5, 39),   // SME_I16I32
    (43, 1, 1, 41),   // SME_B16B16
    (42, 1, 1, 42),   // SME_F16F16
    (36, 4, 0xf, 26), // SME_I8I32
    (35, 1, 1, 27),   // SME_F16F32
    (34, 1, 1, 28),   // SME_B16F32
    (33, 1, 1, 40),   // SME_BI32I32
    (32, 1, 1, 29),   // SME_F32F32
];
