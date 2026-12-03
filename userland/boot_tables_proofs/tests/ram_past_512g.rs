// NONOS Operating System (AGPL-3.0-or-later)
//! RAM at 1 TiB, where Apple's M3 and later start it, with an AIC in place of
//! a GIC: past the first level 0 entry, each half takes a level 1 table of
//! its own, RAM is identity and direct mapped there as RAM, and the AIC's
//! register block and event window are Device memory in both halves.

use boot_tables_proofs::arch::aarch64::mmu::probe_window::has_l2;
use boot_tables_proofs::probe::{self, KERNEL_SPACE_START};
use boot_tables_proofs::{Aic, BootInfo, MemoryRegion, MemoryType, Window};

const GIB: u64 = 1 << 30;
const TIB: u64 = 1024 * GIB;
const AIC_CORE: u64 = 0x2_8e10_0000;
const AIC_EVENT: u64 = 0x2_8e8c_0000;

#[test]
fn ram_at_one_tebibyte_and_the_aic_are_mapped_in_both_halves() {
    probe::build(&BootInfo {
        regions: vec![MemoryRegion {
            base: TIB,
            size: 4 * GIB,
            region_type: MemoryType::Available,
        }],
        uart: Window { base: 0x2_8520_0000, size: 0x4000 },
        aic: Some(Aic { core: (AIC_CORE, 0x18_0000), event: Some((AIC_EVENT, 0x4000)) }),
        ..BootInfo::default()
    });
    for gib in 0..4 {
        let pa = TIB + gib * GIB;
        assert!(has_l2(pa, false) && has_l2(pa, true), "{pa:#x}");
        for va in [pa, KERNEL_SPACE_START + pa] {
            let leaf = probe::walk(va).unwrap();
            assert_eq!((leaf.output, leaf.level), (pa, 2), "{va:#x}");
            assert_eq!(leaf.attr_index(), probe::ram_attr());
        }
    }
    assert!(probe::walk(TIB + 4 * GIB).is_none());
    assert!(!has_l2(TIB + 4 * GIB, false));
    for register in [AIC_CORE, AIC_CORE + 0x17_ffff, AIC_EVENT] {
        for va in [register, KERNEL_SPACE_START + register] {
            let leaf = probe::walk(va).unwrap();
            assert_eq!(leaf.output, register & !((2 << 20) - 1), "{va:#x}");
            assert_eq!(leaf.attr_index(), probe::device_attr());
            assert!(!leaf.executable());
        }
    }
}
