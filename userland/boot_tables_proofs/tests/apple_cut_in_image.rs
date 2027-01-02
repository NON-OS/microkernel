// NONOS Operating System (AGPL-3.0-or-later)
//! A bound inside a 2 MiB block that is wholly text, or wholly read-only data,
//! of an image placed as an Apple loader places it: the block is cut in both
//! halves and keeps its permissions.

use boot_tables_proofs::leaves::crossing;
use boot_tables_proofs::probe::{self, KERNEL_SPACE_START};
use boot_tables_proofs::{BootInfo, MemoryRegion, MemoryType};

const TIB: u64 = 1 << 40;
const BLOCK: u64 = 2 << 20;

fn build() {
    let ram = MemoryRegion { base: TIB, size: 24 << 30, region_type: MemoryType::Available };
    probe::build(&BootInfo { regions: vec![ram], ..BootInfo::default() });
}

#[test]
fn a_bound_inside_the_image_cuts_its_block_and_keeps_its_permissions() {
    let text = (TIB + 50 * BLOCK + 0x8_0000, TIB + 54 * BLOCK + 0x1000);
    let image = (text.0, TIB + 60 * BLOCK + 0x3000);
    probe::place_image(text, image);
    let (in_text, in_data) = (TIB + 52 * BLOCK + 0x7000, TIB + 57 * BLOCK + 0x9000);
    probe::set_cuts([in_text, 0, in_data, 0].into_iter());
    build();
    for (edge, runs) in [(in_text, true), (in_data, false)] {
        assert_eq!(crossing(edge).len(), 0, "{edge:#x}");
        for at in [edge - 0x1000, edge, edge & !(BLOCK - 1), edge | (BLOCK - 0x1000)] {
            for va in [at, KERNEL_SPACE_START + at] {
                let leaf = probe::walk(va).unwrap();
                assert_eq!((leaf.output, leaf.level, leaf.executable()), (at, 3, runs), "{va:#x}");
            }
        }
    }
    assert_eq!(probe::walk(TIB + 53 * BLOCK).unwrap().level, 2, "one without a bound stays whole");
}
