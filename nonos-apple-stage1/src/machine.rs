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

//! What the stage needs to know about the machine, read from the ADT: RAM,
//! the AIC, every core and how to start it, the window of the power manager and
//! the console UART. Everything is checked as it is read; a tree that does
//! not describe a machine the stage can boot is refused, by what it lacks.

use crate::adt::{Adt, AdtError, Lineage};
use crate::adt_dart::{DartError, Darts};

/// The most cores the stage keeps: The largest parts of Apple have 32.
pub const MAX_CPUS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineError {
    /// The tree itself could not be read where the stage looked.
    Adt(AdtError),
    /// `/chosen` lacks RAM, or describes none.
    NoRam,
    /// No AIC this stage knows under `/arm-io/aic`.
    NoAic,
    /// No core, more than `MAX_CPUS`, or none marked running.
    BadCpus,
    /// No power manager window to start cores through.
    NoPmgr,
    /// `/arm-io` does not name the SoC as `arm-io,t<number>`.
    NoChip,
}

impl From<AdtError> for MachineError {
    fn from(e: AdtError) -> Self {
        MachineError::Adt(e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aic {
    /// 1, 2 or 3, from `compatible` "aic,N".
    pub revision: u32,
    pub base: u64,
    pub size: u64,
    /// The event register: inside the core window on AIC1, at the core base
    /// plus `aic-iack-offset` from AIC2 on.
    pub event: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cpu {
    /// The MPIDR affinity of the core: core in Aff0, cluster in Aff1, die in Aff2.
    pub mpidr: u64,
    pub die: u32,
    pub cluster: u32,
    pub core: u32,
    /// Its implementation registers, the first of which holds RVBAR.
    pub impl_reg: u64,
    /// The core iBoot runs the stage on.
    pub boot: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Machine {
    /// The SoC number, 0x8142 for "arm-io,t8142".
    pub chip: u32,
    pub dram_base: u64,
    pub dram_size: u64,
    pub aic: Aic,
    /// The first window of the power manager, which cores are started through.
    pub pmgr: (u64, u64),
    pub uart: Option<(u64, u64)>,
    pub cpus: [Option<Cpu>; MAX_CPUS],
    pub cpu_count: usize,
    /// The DARTs under `/arm-io` and their mappers, or why none is taken.
    pub darts: Result<Darts, DartError>,
    /// The keyboard and the coprocessor of the trackpad, None when the ADT has none.
    pub mtp: Option<Result<crate::adt_mtp::Mtp, crate::adt_mtp::MtpError>>,
    /// The device addresses its DART is meant to hand out, base and length.
    pub mtp_range: Option<(u64, u64)>,
    /// The window of the watchdog, which the kernel restarts the machine through.
    pub wdt: Option<(u64, u64)>,
    /// The ASC window of the SMC, which the kernel wakes the SMC through.
    pub smc: Option<(u64, u64)>,
    /// The power domains behind the devices drivers will need.
    pub power: crate::adt_power::Power,
    /// The region its shared buffer lies in.
    pub smc_region: Option<(u64, u64)>,
}

/// A CPU node `reg`: core in bits 7:0, cluster in 10:8, die in 14:11.
fn split_cpu_reg(reg: u32) -> (u32, u32, u32) {
    (reg & 0xff, (reg >> 8) & 0x7, (reg >> 11) & 0xf)
}

/// "t8142" from "arm-io,t8142", as a number read in hex.
fn chip_of(compatible: &[u8]) -> Option<u32> {
    let s = compatible.split(|b| *b == 0).find_map(|s| s.strip_prefix(b"arm-io,t"))?;
    if s.is_empty() || s.len() > 8 {
        return None;
    }
    s.iter().try_fold(0u32, |acc, b| Some(acc << 4 | (*b as char).to_digit(16)?))
}

pub fn read(adt: &Adt) -> Result<Machine, MachineError> {
    let chosen = adt.path("/chosen").ok_or(MachineError::NoRam)?;
    let dram_base = chosen.u64("dram-base").map_err(|_| MachineError::NoRam)?;
    let dram_size = chosen.u64("dram-size").map_err(|_| MachineError::NoRam)?;
    if dram_size == 0 || dram_base.checked_add(dram_size).is_none() {
        return Err(MachineError::NoRam);
    }
    let arm_io = adt.path("/arm-io").ok_or(MachineError::NoChip)?;
    let chip = arm_io.prop("compatible").and_then(chip_of).ok_or(MachineError::NoChip)?;

    let aic_node = adt.path("/arm-io/aic").ok_or(MachineError::NoAic)?;
    let revision = (1..=3)
        .find(|r| match r {
            1 => aic_node.is_compatible("aic,1"),
            2 => aic_node.is_compatible("aic,2"),
            _ => aic_node.is_compatible("aic,3"),
        })
        .ok_or(MachineError::NoAic)?;
    let (base, size) = Lineage::<8>::of(adt, "/arm-io/aic").ok_or(MachineError::NoAic)?.reg(0)?;
    let event = if revision == 1 {
        base
    } else {
        let iack = aic_node.u64("aic-iack-offset").map_err(|_| MachineError::NoAic)?;
        if iack.checked_add(4).is_none_or(|end| end > size) {
            return Err(MachineError::NoAic);
        }
        base + iack
    };
    let aic = Aic { revision, base, size, event };

    let pmgr = Lineage::<8>::of(adt, "/arm-io/pmgr").ok_or(MachineError::NoPmgr)?.reg(0)?;
    let uart = Lineage::<8>::of(adt, "/arm-io/uart0").and_then(|l| l.reg(0).ok());

    let mut cpus = [None; MAX_CPUS];
    let mut cpu_count = 0;
    let mut booted = 0;
    for node in adt.path("/cpus").ok_or(MachineError::BadCpus)?.children() {
        let slot = cpus.get_mut(cpu_count).ok_or(MachineError::BadCpus)?;
        let reg = node.u32("reg").map_err(|_| MachineError::BadCpus)?;
        let (core, cluster, die) = split_cpu_reg(reg);
        let impl_reg = node.prop("cpu-impl-reg").ok_or(MachineError::BadCpus)?;
        let impl_reg = impl_reg.get(..8).and_then(|b| b.try_into().ok()).map(u64::from_le_bytes);
        let impl_reg = impl_reg.filter(|at| at % 8 == 0).ok_or(MachineError::BadCpus)?;
        let boot =
            node.prop("state").is_some_and(|s| s.split(|b| *b == 0).next() == Some(b"running"));
        booted += usize::from(boot);
        let mpidr = u64::from(core) | u64::from(cluster) << 8 | u64::from(die) << 16;
        *slot = Some(Cpu { mpidr, die, cluster, core, impl_reg, boot });
        cpu_count += 1;
    }
    if cpu_count == 0 || booted != 1 {
        return Err(MachineError::BadCpus);
    }
    let darts = crate::adt_dart::find(adt);
    let mtp = crate::adt_mtp::find(adt);
    let parent = mtp.and_then(Result::ok).map(|m| m.iommu_parent);
    let mtp_range = parent.and_then(|p| crate::adt_mtp_range::find(adt, p));
    let wdt = crate::kernel_tree_wdt::find(adt);
    let smc = crate::kernel_tree_smc::find(adt);
    let smc_region = crate::kernel_tree_smc::region(adt, (dram_base, dram_size));
    Ok(Machine {
        chip,
        dram_base,
        dram_size,
        aic,
        pmgr,
        uart,
        cpus,
        cpu_count,
        darts,
        mtp,
        mtp_range,
        wdt,
        smc,
        power: crate::adt_power::find(adt),
        smc_region,
    })
}
