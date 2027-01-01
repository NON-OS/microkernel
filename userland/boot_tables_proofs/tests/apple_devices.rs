// NONOS Operating System (AGPL-3.0-or-later)
//! The MTP of an Apple machine, watchdog and SMC windows are mapped as device
//! memory, one to one, with the mailbox of the SMC at +0x8000 in its window; and
//! the place of the mailbox here is the kernel.

use boot_tables_proofs::arch::aarch64::mmu::probe;
use boot_tables_proofs::{BootInfo, MemoryRegion, MemoryType, Mtp, Window};

const MIB2: u64 = 2 << 20;

fn m5() -> BootInfo {
    let ram =
        MemoryRegion { base: 0x10_0000_0000, size: 1 << 30, region_type: MemoryType::Available };
    BootInfo {
        regions: vec![ram],
        uart: Window { base: 0x3_9b20_0000, size: 0x4000 },
        mtp: Ok(Some(Mtp {
            asc: Some((0x3_8200_0000, 0x48_8000)),
            mailbox: (0x3_8240_8000, 0x4000),
            config: (0x3_8240_c000, 0x4000),
            data: (0x3_8241_0000, 0x4000),
        })),
        wdt: Ok(Some((0x2_82b0_0000, 0x4000))),
        smc: Ok(Some((0x2_7c60_0000, 0x10_0000))),
        ..BootInfo::default()
    }
}

#[test]
fn mtp_watchdog_and_smc_mailbox_are_device() {
    probe::build(&m5());
    for phys in [0x3_8200_0000u64, 0x3_8240_8000, 0x3_8241_0000, 0x2_82b0_0000, 0x2_7c60_8000] {
        let leaf = probe::walk(phys & !(MIB2 - 1)).unwrap_or_else(|| panic!("{phys:#x} unmapped"));
        assert_eq!(leaf.output, phys & !(MIB2 - 1));
        assert_eq!(leaf.attr_index(), probe::device_attr(), "{phys:#x} is not device");
    }
}

#[test]
fn the_mailbox_offset_is_the_kernel_s() {
    let kernel = include_str!("../../../src/arch/aarch64/apple/smc_window.rs");
    let line = "pub const MAILBOX: (u64, u64) = (0x8000, 0x4000);";
    assert!(kernel.contains(line), "smc_window.rs moved the mailbox");
}
