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

//! The record of the CPU that asks, read back from its registers.

use core::arch::asm;

use super::record::Record;
use crate::arch::aarch64::asm::vectors_el1_addr;
use crate::arch::aarch64::cpu::{has_pmu, hwcap, hwcap_read};
use crate::arch::aarch64::fpu::{sme_switch, while_open};
use crate::arch::aarch64::mmu::trampoline::geometry;
use crate::arch::aarch64::security::{pac, spectre};

macro_rules! read {
    ($name:literal) => {{
        let v: u64;
        // SAFETY: EL1 reads a register of its own that this CPU has, asked
        // of its ID registers where not every CPU does; nothing changes.
        unsafe { asm!(concat!("mrs {}, ", $name), out(reg) v, options(nomem, nostack, preserves_flags)) };
        v
    }};
    // Only where the 4-bit ID field at `shift` is at least `min`, else 0.
    ($name:literal if $id:expr, $shift:literal, $min:literal) => {
        if $id >> $shift & 0xf >= $min { read!($name) } else { 0 }
    };
}

/// With no task on this CPU: the vector length is asked for by opening SME.
pub(super) fn this_cpu() -> Record {
    let ids = hwcap_read::read();
    let pfr0 = ids.pfr0;
    let (mmfr1, dfr0) = (read!("id_aa64mmfr1_el1"), read!("id_aa64dfr0_el1"));
    let vectors = read!("vbar_el1");
    let trampoline = vectors == geometry::BASE;
    Record {
        sctlr: read!("sctlr_el1"),
        tcr: read!("tcr_el1"),
        mair: read!("mair_el1"),
        ttbr1: read!("ttbr1_el1"),
        vectors_wrong: u64::from(!trampoline && vectors != vectors_el1_addr()),
        // PSTATE.PAN, UAO and SSBS by encoding, each at its own bit. SSBS is
        // readable from FEAT_SSBS2 on; before it SCTLR_EL1.DSSBS stands for it.
        pstate: read!("s3_0_c4_c2_3" if mmfr1, 20, 1)
            | read!("s3_0_c4_c2_4" if ids.mmfr2, 4, 1)
            | read!("s3_3_c4_c2_6" if ids.pfr1, 4, 2),
        cpacr: read!("cpacr_el1"),
        cntkctl: read!("cntkctl_el1"),
        mdscr: read!("mdscr_el1"),
        pmuserenr: if has_pmu(dfr0) { read!("pmuserenr_el0") } else { 0 },
        gcr: read!("s3_0_c1_c0_6" if ids.pfr1, 8, 2),
        zcr: while_open(|| read!("s3_0_c1_c2_0" if pfr0, 32, 1)),
        key_wrong: u64::from(!pac::kernel_key_here()),
        isar1: ids.isar1,
        isar2: ids.isar2,
        pfr1: ids.pfr1,
        mmfr0: ids.mmfr0,
        hwcap: hwcap::hwcaps(&ids, sme_switch::offered()),
        svl: sme_switch::length_here(),
        ctr: read!("ctr_el0"),
        dczid: read!("dczid_el0"),
        cntfrq: read!("cntfrq_el0"),
        open: spectre::open_here(trampoline),
    }
}
