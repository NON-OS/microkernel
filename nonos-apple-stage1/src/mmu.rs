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

//! The identity map the stage runs its heavy work under, and the entries it
//! is built from.
//!
//! iBoot enters with the MMU off, where every access is Device memory:
//! uncached, and faulting on any unaligned access. Verifying a kernel's
//! signatures and proof that way would crawl. So the stage maps everything
//! one to one at EL2, 4 KiB granule, 48-bit addresses, 1 GiB blocks: each
//! gigabyte that lies wholly in RAM Normal write-back cacheable, every other
//! gigabyte Device-nGnRnE and never executable. The level 0 entries reach
//! as many 512 GiB slots as RAM does (an M3 or later starts RAM at 1 TiB).
//! This file only builds the entries; `on` and `off` in cpu.rs write the
//! registers. Descriptor fields are the Arm ARM's (DDI 0487, D8.3).

pub const ENTRIES: usize = 512;
pub const GIB: u64 = 1 << 30;
const SLOT: u64 = ENTRIES as u64 * GIB;
/// 512 GiB slots the map can reach: RAM up to 2 TiB.
pub const SLOTS: usize = 4;

/// MAIR_EL2: index 0 Device-nGnRnE, index 1 Normal write-back
/// read/write-allocate, inner and outer.
pub const MAIR: u64 = 0xff << 8;
const ATTR_DEVICE: u64 = 0 << 2;
const ATTR_NORMAL: u64 = 1 << 2;
const VALID: u64 = 1 << 0;
const TABLE: u64 = 1 << 1;
const AF: u64 = 1 << 10;
const INNER_SHAREABLE: u64 = 3 << 8;
/// PXN and UXN, both: whichever the translation regime reads, device
/// memory is never executed.
const XN: u64 = 3 << 53;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapError {
    /// RAM reaches past what `SLOTS` level 1 tables cover.
    RamTooHigh,
    /// RAM's base or end is not on a gigabyte.
    RamUnaligned,
}

/// A 1 GiB block descriptor for the gigabyte at `pa`.
pub fn block(pa: u64, ram: bool) -> u64 {
    if ram {
        pa | ATTR_NORMAL | INNER_SHAREABLE | AF | VALID
    } else {
        pa | ATTR_DEVICE | AF | XN | VALID
    }
}

/// A table descriptor pointing at the level 1 table at `pa`.
pub fn table(pa: u64) -> u64 {
    pa | TABLE | VALID
}

/// Fill `l0` and the `l1` tables for RAM `[base, base + size)`: the slots
/// from 0 to the last RAM reaches, every gigabyte in them mapped, RAM's
/// Normal and the rest Device. `l1_pa(i)` is level 1 table `i`'s physical
/// address. Returns how many slots were mapped.
pub fn build(
    base: u64,
    size: u64,
    l0: &mut [u64; ENTRIES],
    l1: &mut [[u64; ENTRIES]; SLOTS],
    l1_pa: impl Fn(usize) -> u64,
) -> Result<usize, MapError> {
    let end = base.checked_add(size).ok_or(MapError::RamTooHigh)?;
    if size == 0 || !base.is_multiple_of(GIB) || !end.is_multiple_of(GIB) {
        return Err(MapError::RamUnaligned);
    }
    let slots = end.div_ceil(SLOT) as usize;
    if slots > SLOTS {
        return Err(MapError::RamTooHigh);
    }
    l0.fill(0);
    for (s, table_entries) in l1.iter_mut().enumerate().take(slots) {
        for (g, entry) in table_entries.iter_mut().enumerate() {
            let pa = s as u64 * SLOT + g as u64 * GIB;
            *entry = block(pa, pa >= base && pa + GIB <= end);
        }
        l0[s] = table(l1_pa(s));
    }
    Ok(slots)
}

/// TCR_EL2 for this map, in the layout the CPU uses: with HCR_EL2.E2H set
/// (Apple's cores hold it at 1) it takes TCR_EL1's layout, TTBR1's walks
/// disabled; without, the EL2 layout. `pa_range` is ID_AA64MMFR0_EL1's
/// PARange, capped at 48 bits.
pub fn tcr(e2h: bool, pa_range: u64) -> u64 {
    let ps = pa_range.min(5);
    // T0SZ 16 (48-bit), inner and outer write-back cacheable walks, inner
    // shareable, 4 KiB granule for TTBR0.
    let common = 16 | (1 << 8) | (1 << 10) | (3 << 12);
    if e2h {
        // EPD1, TG1 = 4 KiB (0b10), IPS.
        common | (1 << 23) | (2 << 30) | (ps << 32)
    } else {
        // RES1 bits 31 and 23, PS.
        common | (1 << 31) | (1 << 23) | (ps << 16)
    }
}
