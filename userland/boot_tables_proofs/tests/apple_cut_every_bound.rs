// NONOS Operating System (AGPL-3.0-or-later)
//! As many bounds as the loader may name, each in a block of its own: none is
//! left inside a block of either half.

use boot_tables_proofs::leaves::crossing;
use boot_tables_proofs::probe;
use boot_tables_proofs::{BootInfo, MemoryRegion, MemoryType};

const TIB: u64 = 1 << 40;
const BLOCK: u64 = 2 << 20;

fn build() {
    let ram = MemoryRegion { base: TIB, size: 24 << 30, region_type: MemoryType::Available };
    probe::build(&BootInfo { regions: vec![ram], ..BootInfo::default() });
}

#[test]
fn every_bound_in_a_block_of_its_own_is_cut_in_both_halves() {
    let bounds: [u64; 12] = core::array::from_fn(|i| TIB + (5 * i as u64 + 1) * BLOCK + 0x5000);
    probe::set_cuts(bounds.into_iter());
    build();
    for bound in bounds {
        for edge in [bound, bound + 0x1000] {
            let left = crossing(edge);
            assert!(left.is_empty(), "{edge:#x} inside {left:x?}");
        }
    }
}
