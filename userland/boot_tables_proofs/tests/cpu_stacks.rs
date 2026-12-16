// NONOS Operating System (AGPL-3.0-or-later)
//! Every CPU's stack in the stack window, on QEMU virt's layout: each slot's
//! lower 32 KiB is that CPU's slot of the image's stack bank, writable RAM
//! nothing runs code from, and the upper half is never mapped, so a stack
//! that runs off its bottom faults on the next slot's empty half.

use boot_tables_proofs::arch::aarch64::boot::stack::{bank_base, bank_top, KernelStack, MAX_CPUS};
use boot_tables_proofs::arch::aarch64::mmu::probe_window::{
    cpu_stack_top, in_window, window_built, window_tables, CPU_L3_TABLES, STACK_SLOT, STACK_WINDOW,
};
use boot_tables_proofs::arch::aarch64::mmu::STACK_SIZE;
use boot_tables_proofs::probe;
use boot_tables_proofs::{BootInfo, MemoryRegion, MemoryType, Window};

#[test]
fn each_cpu_stack_is_its_bank_slot_with_a_gap_below() {
    assert!(cpu_stack_top(0).is_none());
    probe::build(&BootInfo {
        regions: vec![MemoryRegion {
            base: 0x4000_0000,
            size: 0x4000_0000,
            region_type: MemoryType::Available,
        }],
        uart: Window { base: 0x0900_0000, size: 0x1000 },
        gic_dist_base: 0x0800_0000,
        gic_redist_base: 0x080a_0000,
        ..BootInfo::default()
    });
    assert!(window_built());
    assert_eq!(window_tables(), CPU_L3_TABLES);
    // The first slot is left empty, so CPU 0 too runs out into the window.
    assert!(probe::walk(STACK_WINDOW).is_none());
    for cpu in 0..MAX_CPUS {
        let top = cpu_stack_top(cpu).unwrap();
        assert!(in_window(top - 1));
        assert_eq!(top, STACK_WINDOW + (cpu as u64 + 1) * STACK_SLOT + STACK_SIZE);
        let bank = bank_base(cpu).unwrap();
        assert_eq!(bank_top(cpu).unwrap(), bank + STACK_SIZE);
        for page in (top - STACK_SIZE..top).step_by(4096) {
            let leaf = probe::walk(page).unwrap();
            assert_eq!(
                (leaf.output, leaf.level),
                (bank + (page - (top - STACK_SIZE)), 3),
                "cpu {cpu}"
            );
            assert_eq!(leaf.attr_index(), probe::ram_attr());
            assert!(!leaf.executable());
        }
        // The upper half of the slot, which the next stack falls into.
        assert!(probe::walk(top).is_none());
        assert!(probe::walk(top + STACK_SIZE - 1).is_none());
    }
    assert!(cpu_stack_top(MAX_CPUS).is_none());
}

#[test]
fn a_stack_spans_its_size_from_a_page_aligned_base() {
    let stack = Box::new(KernelStack::new());
    assert_eq!(stack.base() % 4096, 0);
    assert_eq!(stack.top() - stack.base(), STACK_SIZE);
}
