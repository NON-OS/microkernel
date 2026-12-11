// NONOS Operating System (AGPL-3.0-or-later)
//! The M5 bounds: RAM at 1 TiB, CTXR D from 0x1000593c000 to 0x1000ec23000
//! and CTRR C at 0x1000f2ec000, none on a 2 MiB block. Each block a bound
//! falls inside is mapped page by page in both halves, attributes those of
//! RAM, and the blocks around them stay blocks.

use boot_tables_proofs::probe::{self, KERNEL_SPACE_START};
use boot_tables_proofs::{BootInfo, MemoryRegion, MemoryType, Window};

const GIB: u64 = 1 << 30;
const TIB: u64 = 1024 * GIB;
const BLOCK: u64 = 2 << 20;
const CUTS: [u64; 3] = [0x1_0005_93c_000, 0x1_000e_c23_000, 0x1_000f_2ec_000];

#[test]
fn every_block_a_bound_falls_inside_is_pages() {
    probe::set_cuts(CUTS.into_iter());
    probe::build(&BootInfo {
        regions: vec![MemoryRegion {
            base: TIB,
            size: 24 * GIB,
            region_type: MemoryType::Available,
        }],
        uart: Window { base: 0x2_8520_0000, size: 0x4000 },
        ..BootInfo::default()
    });
    for cut in CUTS {
        for pa in [cut - 0x1000, cut, cut + 0x1000, cut & !(BLOCK - 1)] {
            for va in [pa, KERNEL_SPACE_START + pa] {
                let leaf = probe::walk(va).unwrap();
                assert_eq!((leaf.output, leaf.level), (pa, 3), "{va:#x}");
                assert_eq!(leaf.attr_index(), probe::ram_attr());
            }
        }
        let next = (cut & !(BLOCK - 1)) + BLOCK;
        for va in [next, KERNEL_SPACE_START + next] {
            assert_eq!(probe::walk(va).unwrap().level, 2, "{va:#x}");
        }
    }
    assert_eq!(probe::walk(TIB).unwrap().level, 2);
}
