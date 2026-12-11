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

//! AT_HWCAP and AT_HWCAP2 for a native program, in the bit of Linux layout
//! (arch/arm64/include/uapi/asm/hwcap.h), from the ID registers as Linux
//! cpufeature.c reads them: each bit is one field at or above one value.
//! Only instruction-set features EL0 can use with nothing set up by the
//! kernel are named; pointer authentication, BTI, MTE and SVE need the
//! kernel part first and are left out. SME is named only once tasks are
//! offered it (`sme_offered`), so a program never finds SME it would take
//! SIGILL for. The spawn path writes these into the start blob as the
//! `hwcap=` and `hwcap2=` words crt1 reads. Pure.

/// The ID registers the words are read from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdRegs {
    pub pfr0: u64,
    pub pfr1: u64,
    pub isar0: u64,
    pub isar1: u64,
    pub isar2: u64,
    pub mmfr0: u64,
    pub mmfr2: u64,
    pub smfr0: u64,
}

use super::hwcap_rules::{Rule, HWCAP, HWCAP2, SME_SUB};

const fn field(reg: u64, low: u32) -> u64 {
    (reg >> low) & 0xf
}

fn bits(rules: &[Rule], r: &IdRegs) -> u64 {
    rules
        .iter()
        .filter(|&&(reg, low, min, _)| field(r.get(reg), low) >= min)
        .fold(0, |w, &(.., b)| w | 1 << b)
}

/// FP and AdvSIMD are signed fields: 0xF marks an absent feature, 0 the base
/// level and 1 half precision with it.
fn fp_simd(pfr0: u64) -> u64 {
    let (fp, simd) = (field(pfr0, 16), field(pfr0, 20));
    let mut w = 0;
    if fp != 0xf {
        w |= 1 << 0 | if fp >= 1 { 1 << 9 } else { 0 }; // FP, FPHP
    }
    if simd != 0xf {
        w |= 1 << 1 | if simd >= 1 { 1 << 10 } else { 0 }; // ASIMD, ASIMDHP
    }
    w
}

/// SME (PFR1.SME), SME2 and SME2p1 (SMFR0.SMEver), and SMFR0
/// sub-features (`SME_SUB`), only when offered.
fn sme(r: &IdRegs, offered: bool) -> u64 {
    if !offered || field(r.pfr1, 24) == 0 {
        return 0;
    }
    let ver = field(r.smfr0, 56);
    let sub = SME_SUB
        .iter()
        .filter(|&&(low, width, min, _)| (r.smfr0 >> low) & ((1 << width) - 1) >= min)
        .fold(0, |w, &(.., b)| w | 1 << b);
    1 << 23 | if ver >= 1 { 1 << 37 } else { 0 } | if ver >= 2 { 1 << 38 } else { 0 } | sub
}

/// AT_HWCAP and AT_HWCAP2.
pub fn hwcaps(r: &IdRegs, sme_offered: bool) -> (u64, u64) {
    (fp_simd(r.pfr0) | bits(&HWCAP, r), bits(&HWCAP2, r) | sme(r, sme_offered))
}
