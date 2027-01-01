// NONOS Operating System (AGPL-3.0-or-later)
//! The register of each power domain is mapped as device memory, one to one
//! and at its high alias. A device nothing is known of maps nothing.

use boot_tables_proofs::probe::{self, KERNEL_SPACE_START};
use boot_tables_proofs::{BootInfo, MemoryRegion, MemoryType, Power, Window};

const MIB2: u64 = 2 << 20;
const FIRST: u64 = 0x2_8070_0108;
const SECOND: u64 = 0x2_8828_4028;

#[test]
fn every_power_register_is_device_in_both_halves() {
    let mut power = Power::NONE;
    (power.domains[0].reg, power.domains[2].reg) = (Some(FIRST), Some(SECOND));
    // Past the count, so no domain of the tree.
    power.domains[3].reg = Some(SECOND + 4 * MIB2);
    power.count = 3;
    let ram =
        MemoryRegion { base: 0x10_0000_0000, size: 1 << 30, region_type: MemoryType::Available };
    probe::build(&BootInfo {
        regions: vec![ram],
        uart: Window { base: 0x3_9b20_0000, size: 0x4000 },
        power: Ok(power),
        ..BootInfo::default()
    });
    for reg in [FIRST, SECOND] {
        for va in [reg, KERNEL_SPACE_START + reg] {
            let leaf = probe::walk(va).unwrap_or_else(|| panic!("{va:#x} unmapped"));
            assert_eq!(leaf.output, reg & !(MIB2 - 1));
            assert_eq!(leaf.attr_index(), probe::device_attr());
            assert!(!leaf.executable());
        }
    }
    assert!(probe::walk(SECOND + 4 * MIB2).is_none());
    assert!(probe::walk(0).is_none(), "no register mapped address zero");
}
