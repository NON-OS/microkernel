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

//! How the stage starts a core: the register writes, worked out from the
//! machine before any is made.
//!
//! A core comes out of reset at the address in RVBAR, the first u64 of its
//! implementation registers (`cpu-impl-reg`): bits 47:12, with bit 0 locking
//! it. iBoot may already have locked it to the stage's own entry, which is
//! why the stage's reset vectors sit at its first byte. The power manager
//! then starts the core: first a system-level bit for it, without which its
//! IRQs never arrive, then its bit in its cluster's start register. The
//! window those registers live in is the power manager's first, plus an
//! offset that depends on the SoC. The facts are m1n1's (smp.c); none of its
//! code is used.

use crate::machine::{Cpu, Machine};

pub const RVBAR_LOCK: u64 = 1 << 0;
pub const RVBAR_ADDR: u64 = 0x0000_ffff_ffff_f000;

/// The bytes of the start registers: the system one at 4, then one of four
/// bytes for each of eight clusters from 8.
const START_LEN: u64 = 0x28;

/// The start registers' offset into the power manager's first window, for
/// the SoCs whose offset is known. Anything else is refused rather than
/// guessed: a write to the wrong offset of the power manager can power
/// down the wrong block.
pub fn start_offset(chip: u32) -> Option<u64> {
    match chip {
        0x8103 | 0x6000 | 0x6001 | 0x6002 => Some(0x5_4000),
        0x8112 | 0x8122 | 0x8132 | 0x8140 | 0x8142 | 0x8152 | 0x6030 => Some(0x3_4000),
        0x6020..=0x6022 => Some(0x2_8000),
        0x6031 | 0x6032 | 0x6034 | 0x6040 | 0x6041 | 0x6050 | 0x6051 => Some(0x8_8000),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// The SoC's start registers are not known.
    UnknownSoc,
    /// The entry is not 4 KiB aligned, or past RVBAR's 48 bits.
    BadEntry,
    /// RVBAR is locked to an address other than the entry.
    LockedElsewhere,
    /// A cluster or core number the start registers cannot express.
    BadCore,
    /// More than one die: the per-die offset is not known here.
    MultiDie,
}

/// One 32-bit or 64-bit MMIO write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write {
    U64 { at: u64, value: u64 },
    U32 { at: u64, value: u32 },
}

/// The writes that start `cpu` at `entry`, given what its RVBAR reads now:
/// the RVBAR write (skipped when it is locked to the entry already), the
/// system-level bit, then the cluster's start bit, in that order.
pub fn writes(
    m: &Machine,
    cpu: &Cpu,
    entry: u64,
    rvbar_now: u64,
) -> Result<[Option<Write>; 3], StartError> {
    let offset = start_offset(m.chip).ok_or(StartError::UnknownSoc)?;
    if entry & !RVBAR_ADDR != 0 {
        return Err(StartError::BadEntry);
    }
    if cpu.die != 0 {
        return Err(StartError::MultiDie);
    }
    // One 32-bit register each: the cluster's start bits, and the system
    // bits four to a cluster. A six-core cluster's fifth and sixth cores
    // share their system bit with the next cluster's first two (the M4 and
    // M5's E-cores with their P-cores); m1n1 writes it so on both, and the
    // stage starts every core, so the bits set in the end are the same.
    if cpu.cluster >= 8 || cpu.core >= 32 || 4 * cpu.cluster + cpu.core >= 32 {
        return Err(StartError::BadCore);
    }
    let rvbar = if rvbar_now & RVBAR_LOCK != 0 {
        if rvbar_now & RVBAR_ADDR != entry {
            return Err(StartError::LockedElsewhere);
        }
        None
    } else {
        Some(Write::U64 { at: cpu.impl_reg, value: entry })
    };
    // Written as Device memory, which faults on a word off its boundary.
    let held = |b: &u64| b.is_multiple_of(4) && b.checked_add(START_LEN).is_some();
    let base = m.pmgr.0.checked_add(offset).filter(held).ok_or(StartError::UnknownSoc)?;
    let system = Write::U32 { at: base + 0x4, value: 1 << (4 * cpu.cluster + cpu.core) };
    let cluster = Write::U32 { at: base + 0x8 + 4 * u64::from(cpu.cluster), value: 1 << cpu.core };
    Ok([rvbar, Some(system), Some(cluster)])
}
