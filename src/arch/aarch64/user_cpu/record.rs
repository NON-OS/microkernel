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

//! What one CPU holds of the state a process depends on, and the comparison of
//! two CPUs. Pure: the registers are read in `read`.

/// One field per thing compared, as the CPU reads it back.
#[derive(Clone, Copy, Debug, Default)]
pub struct Record {
    pub sctlr: u64,
    pub tcr: u64,
    pub mair: u64,
    pub ttbr1: u64,
    /// 0 with the vectors of the kernel or the trampoline installed.
    pub vectors_wrong: u64,
    /// PAN, UAO and SSBS, each where the CPU has it.
    pub pstate: u64,
    pub cpacr: u64,
    pub cntkctl: u64,
    pub mdscr: u64,
    pub pmuserenr: u64,
    pub gcr: u64,
    pub zcr: u64,
    /// 0 with the kernel key in the registers and in the block of the CPU.
    pub key_wrong: u64,
    pub isar1: u64,
    pub isar2: u64,
    pub pfr1: u64,
    pub mmfr0: u64,
    pub hwcap: (u64, u64),
    /// Bytes of a streaming vector as tasks are granted it.
    pub svl: u64,
    pub ctr: u64,
    pub dczid: u64,
    pub cntfrq: u64,
    /// A bit for each speculation issue this CPU is left open to.
    pub open: u64,
}

/// What is wrong, and the bits it is wrong in.
pub type Refusal = (&'static str, u64);

#[derive(Clone, Copy)]
enum Rule {
    Same,
    /// No bit the boot CPU does not have as well.
    NoneMore,
    Zero,
}

/// FPEN and SMEN follow the task a CPU runs; the rest of CPACR_EL1 is fixed.
const CPACR_OF_THE_TASK: u64 = 0b11 << 20 | 0b11 << 24;
/// APA, API, GPA and GPI: with which algorithm a pointer is signed. A thread
/// takes the return addresses it signed to the next CPU.
const ISAR1_PAUTH: u64 = 0xff00_0ff0;
/// GPA3 and APA3.
const ISAR2_PAUTH: u64 = 0xff00;
/// BT, SSBS, MTE and SME.
const PFR1_USED: u64 = 0x0f00_0fff;
/// PARange and ASIDBits: one allocator hands out frames and ASIDs for all.
const MMFR0_WIDTHS: u64 = 0xff;

impl Record {
    fn rows(&self) -> [(&'static str, Rule, u64); 24] {
        use Rule::{NoneMore, Same, Zero};
        [
            ("SCTLR_EL1", Same, self.sctlr),
            ("TCR_EL1", Same, self.tcr),
            ("MAIR_EL1", Same, self.mair),
            ("TTBR1_EL1", Same, self.ttbr1),
            ("VBAR_EL1", Zero, self.vectors_wrong),
            ("PSTATE", Same, self.pstate),
            ("CPACR_EL1", Same, self.cpacr & !CPACR_OF_THE_TASK),
            ("CNTKCTL_EL1", Same, self.cntkctl),
            ("MDSCR_EL1", Same, self.mdscr),
            ("PMUSERENR_EL0", Same, self.pmuserenr),
            ("GCR_EL1", Same, self.gcr),
            ("ZCR_EL1", Same, self.zcr),
            ("the kernel pointer key", Zero, self.key_wrong),
            ("ID_AA64ISAR1_EL1", Same, self.isar1 & ISAR1_PAUTH),
            ("ID_AA64ISAR2_EL1", Same, self.isar2 & ISAR2_PAUTH),
            ("ID_AA64PFR1_EL1", Same, self.pfr1 & PFR1_USED),
            ("ID_AA64MMFR0_EL1", Same, self.mmfr0 & MMFR0_WIDTHS),
            ("HWCAP", Same, self.hwcap.0),
            ("HWCAP2", Same, self.hwcap.1),
            ("the streaming vector length", Same, self.svl),
            ("CTR_EL0", Same, self.ctr),
            ("DCZID_EL0", Same, self.dczid),
            ("CNTFRQ_EL0", Same, self.cntfrq),
            ("speculation", NoneMore, self.open),
        ]
    }
}

/// Why `here` may not run what `boot` runs, `None` when it may.
pub fn refusal(boot: &Record, here: &Record) -> Option<Refusal> {
    let pairs = boot.rows().into_iter().zip(here.rows());
    let wrong = pairs.map(|((name, rule, boot), (_, _, here))| match rule {
        Rule::Same => (name, boot ^ here),
        Rule::NoneMore => (name, here & !boot),
        Rule::Zero => (name, here),
    });
    wrong.into_iter().find(|&(_, bits)| bits != 0)
}
