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

//! A level 1 table for each 512 GiB of physical address space the boot maps
//! reach, in either half.
//!
//! One level 0 entry spans 512 GiB (Arm ARM, DDI 0487, the 4 KiB granule's
//! level 0). The identity map and the direct map each used to hang off one
//! level 1 table, so nothing at or above 512 GiB could be mapped. Apple's M3
//! and later start RAM at 1 TiB: an M5's device tree gives dram-base
//! 0x100_0000_0000. Every boot map now finds its level 1 table here, by the
//! level 0 slot of the address, and its level 2 table under that.

use core::sync::atomic::{AtomicUsize, Ordering};

use super::geometry::{DIRECT_L0_INDEX, ENTRIES, GIB};
use super::l2_pool::{existing_l2, l2_under};
use super::state::{self, PageTable};

/// What one level 0 entry spans.
const SLOT_SPAN: u64 = ENTRIES as u64 * GIB;

/// Level 1 tables for slots past the first in either half: RAM at 1 TiB
/// takes one in each, which leaves room for RAM and registers in a few more.
const L1_POOL: usize = 6;
static mut EXTRA_L1: [PageTable; L1_POOL] = [const { PageTable::new() }; L1_POOL];
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Which boot map an address is wanted in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Half {
    /// TTBR0's one to one map.
    Identity,
    /// TTBR1's direct map, at the address plus `KERNEL_SPACE_START`.
    Direct,
}

/// The level 0 index that maps `pa` in `half`, or `None` past what that half
/// can hold: the identity map ends where the kernel half begins.
fn l0_index(pa: u64, half: Half) -> Option<usize> {
    let slot = usize::try_from(pa / SLOT_SPAN).ok()?;
    let index = match half {
        Half::Identity => slot,
        Half::Direct => DIRECT_L0_INDEX.checked_add(slot)?,
    };
    let bound = match half {
        Half::Identity => DIRECT_L0_INDEX,
        Half::Direct => ENTRIES,
    };
    (index < bound).then_some(index)
}

fn pool_addr(slot: usize) -> u64 {
    // SAFETY: an address, formed without a reference to the static.
    // Physical: a descriptor holds it, and the kernel may run high.
    super::image_pa(unsafe { core::ptr::addr_of!((*core::ptr::addr_of!(EXTRA_L1))[slot]) as u64 })
}

/// # Safety
/// No other reference to `EXTRA_L1[slot]` may be live while the result is.
unsafe fn pool(slot: usize) -> &'static mut PageTable {
    &mut (*core::ptr::addr_of_mut!(EXTRA_L1))[slot]
}

/// The level 1 table under level 0 entry `index`: the identity map's and the
/// direct map's first are fixed; any other comes from the pool, installed
/// when `install` and the entry is empty. `None` when the pool is spent or
/// the entry is not a table from it.
///
/// # Safety
/// Boot CPU or the kernel map's lock held; nothing else refers to level 0 or
/// the table returned.
unsafe fn l1_at(index: usize, install: bool) -> Option<&'static mut PageTable> {
    if index == 0 {
        return Some(state::l1());
    }
    if index == DIRECT_L0_INDEX {
        return Some(state::l1_high());
    }
    let l0 = state::l0();
    if let Some(at) = l0.table_address(index) {
        let used = NEXT.load(Ordering::Relaxed).min(L1_POOL);
        return (0..used).find(|slot| pool_addr(*slot) == at).map(|slot| pool(slot));
    }
    if !install || l0.is_valid(index) {
        return None;
    }
    let slot = crate::arch::aarch64::boot_cell::fetch_add(&NEXT, 1);
    if slot >= L1_POOL {
        NEXT.store(L1_POOL, Ordering::Relaxed);
        return None;
    }
    l0.set_table(index, pool_addr(slot));
    Some(pool(slot))
}

/// The gigabyte `pa` is in, as its level 1 index.
pub(super) fn l1_index(pa: u64) -> usize {
    ((pa / GIB) % ENTRIES as u64) as usize
}

/// The level 2 table for the gigabyte holding `pa` in `half`, installing the
/// level 1 and level 2 tables it needs. `None` when `pa` is past the half or
/// a pool is spent.
///
/// # Safety
/// As for `l1_at`; nothing else refers to the table returned.
pub(super) unsafe fn l2_for(pa: u64, half: Half) -> Option<&'static mut PageTable> {
    let l1 = l1_at(l0_index(pa, half)?, true)?;
    l2_under(l1, l1_index(pa))
}

/// The level 2 table already mapping the gigabyte holding `pa` in `half`.
///
/// # Safety
/// As for `l2_for`.
pub(super) unsafe fn existing_l2_for(pa: u64, half: Half) -> Option<&'static mut PageTable> {
    let l1 = l1_at(l0_index(pa, half)?, false)?;
    existing_l2(l1, l1_index(pa))
}
