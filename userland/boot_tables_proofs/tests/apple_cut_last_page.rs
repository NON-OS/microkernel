// NONOS Operating System (AGPL-3.0-or-later)
//! An Apple range names its first page and its last. One whose last page is
//! the first of a 2 MiB block ends inside that block, which is cut in both
//! halves, also where a bound of zero before it was left out.

use boot_tables_proofs::leaves::crossing;
use boot_tables_proofs::probe;
use boot_tables_proofs::{BootInfo, MemoryRegion, MemoryType};

const TIB: u64 = 1 << 40;
const BLOCK: u64 = 2 << 20;

fn build() {
    let ram = |base| MemoryRegion { base, size: 1 << 30, region_type: MemoryType::Available };
    probe::build(&BootInfo { regions: vec![ram(0), ram(TIB)], ..BootInfo::default() });
}

#[test]
fn a_range_that_ends_with_the_first_page_of_a_block_is_cut_there() {
    let (first, last) = (TIB + 3 * BLOCK, TIB + 9 * BLOCK);
    // The first bound of the first range was zero, and the stage left it out.
    probe::set_cuts([TIB + BLOCK + 0x4000, first, last, 0].into_iter());
    build();
    for edge in [first, last, last + 0x1000, TIB + BLOCK + 0x4000] {
        assert_eq!(crossing(edge).len(), 0, "{edge:#x}");
    }
    assert_eq!(probe::walk(last).unwrap().level, 3);
    assert_eq!(probe::walk(0).unwrap().level, 2, "zero names no bound");
}
