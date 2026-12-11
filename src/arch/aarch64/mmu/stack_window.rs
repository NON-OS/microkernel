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

//! The stack window: a range of TTBR1 that holds kernel stacks and nothing
//! else, one level 0 entry the shared layout reserves for it
//! (memory/layout, KSTACK_WINDOW_BASE). Each stack has a 64 KiB slot aligned to 64 KiB; its 32 KiB sit in
//! the lower half and the upper half is never mapped. A stack that runs off
//! its bottom lands in the empty upper half of the slot below, so the first
//! access past it faults, and an address in the window is inside a stack
//! exactly when bit 15 is clear, which the exception entry can test without
//! touching memory.
//!
//! The CPU stacks are the `CPU_SLOTS` slots after the first, backed by the
//! image stack bank (boot/stack): they are needed before the frame
//! allocator exists, when the boot CPU starts the others. The first slot is
//! left empty so that the stack of CPU 0, too, runs out into the window and not
//! below it, where the test of the entry would not see it.

use core::sync::atomic::{AtomicBool, Ordering};

use super::geometry::{BLOCK_2M, ENTRIES};
use super::state::{self, PageTable};
use super::PageAttributes;

pub const STACK_WINDOW: u64 = crate::memory::layout::KSTACK_WINDOW_BASE;
pub const STACK_SLOT: u64 = 64 * 1024;
pub const STACK_SIZE: u64 = 32 * 1024;
pub const CPU_SLOTS: usize = 256;

const PAGE_4K: u64 = 4096;
const STACK_L0_INDEX: usize = ((STACK_WINDOW >> 39) & 0x1FF) as usize;
pub(super) const CPU_L3_TABLES: usize = ((CPU_SLOTS as u64 + 1) * STACK_SLOT).div_ceil(BLOCK_2M) as usize;

const _: () = assert!(STACK_L0_INDEX == 509);
const _: () = assert!(crate::memory::layout::KSTACK_WINDOW_SIZE == ENTRIES as u64 * ENTRIES as u64 * BLOCK_2M);
const _: () = assert!(STACK_SIZE * 2 == STACK_SLOT);
const _: () = assert!(CPU_L3_TABLES <= ENTRIES);

static mut STACK_L1: PageTable = PageTable::new();
static mut STACK_L2: PageTable = PageTable::new();
static mut STACK_L3: [PageTable; CPU_L3_TABLES] = [PageTable::new(); CPU_L3_TABLES];
static BUILT: AtomicBool = AtomicBool::new(false);

fn table_pa(table: *const PageTable) -> u64 {
    // Physical: a descriptor holds it, and the kernel may run high.
    super::image_pa(table as u64)
}

/// Hang the window tables off level 0, with no stack mapped yet.
///
/// # Safety
/// The boot CPU, building the tables before the MMU is on, as
/// `tables_build::build` does.
pub(super) unsafe fn build() {
    let l1 = &mut *core::ptr::addr_of_mut!(STACK_L1);
    let l2 = &mut *core::ptr::addr_of_mut!(STACK_L2);
    state::l0().set_table(STACK_L0_INDEX, table_pa(core::ptr::addr_of!(STACK_L1)));
    l1.set_table(0, table_pa(core::ptr::addr_of!(STACK_L2)));
    for index in 0..CPU_L3_TABLES {
        l2.set_table(index, table_pa(core::ptr::addr_of!((*core::ptr::addr_of!(STACK_L3))[index])));
    }
    BUILT.store(true, Ordering::Relaxed);
}

/// Map CPU slot the stack of `slot` onto the 32 KiB at `phys`.
///
/// # Safety
/// As for `build`, after it; `phys` page aligned, 32 KiB nothing else maps
/// writable as a stack.
pub(super) unsafe fn map_cpu_stack(slot: usize, phys: u64) -> bool {
    if slot >= CPU_SLOTS || !phys.is_multiple_of(PAGE_4K) || !BUILT.load(Ordering::Relaxed) {
        return false;
    }
    let attrs = PageAttributes::kernel_data();
    let first = slot_base(slot) - STACK_WINDOW;
    for page in 0..(STACK_SIZE / PAGE_4K) {
        let offset = first + page * PAGE_4K;
        let table = (offset / BLOCK_2M) as usize;
        let index = ((offset / PAGE_4K) % ENTRIES as u64) as usize;
        let l3 = &mut (*core::ptr::addr_of_mut!(STACK_L3))[table];
        l3.set_page(index, phys + page * PAGE_4K, &attrs);
    }
    true
}

/// Whether `build` has run.
pub(super) fn built() -> bool {
    BUILT.load(Ordering::Relaxed)
}

/// The level 2 table of the window.
///
/// # Safety
/// The caller is the only one editing it: entries below CPU_L3_TABLES were
/// set at build, and thread_stacks edits the rest under its lock.
pub(super) unsafe fn l2() -> &'static mut PageTable {
    &mut *core::ptr::addr_of_mut!(STACK_L2)
}

fn slot_base(slot: usize) -> u64 {
    STACK_WINDOW + (slot as u64 + 1) * STACK_SLOT
}

/// The top of CPU slot `slot` stack in the window, once the window exists.
pub fn cpu_stack_top(slot: usize) -> Option<u64> {
    (slot < CPU_SLOTS && BUILT.load(Ordering::Relaxed)).then(|| slot_base(slot) + STACK_SIZE)
}

/// Whether `addr` is in the window.
pub fn in_window(addr: u64) -> bool {
    addr >= STACK_WINDOW && addr - STACK_WINDOW < crate::memory::layout::KSTACK_WINDOW_SIZE
}
